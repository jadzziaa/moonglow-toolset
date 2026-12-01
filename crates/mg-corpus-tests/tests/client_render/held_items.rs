//! Four readings in one module and one start of the client: how it poses
//! held items that have a `default` animation (flails and morningstars);
//! whether it draws a rider's tower shield, and where; at which scale a
//! goblin and a tanarukk play a supermodel's supermodel's animation; and
//! whether it draws the tail of a creature with no `tail` node (a bodak).
//!
//! `MG_HELD_CLIENT=1` runs the client; without it [`held_items`] makes the
//! module, runs it in a private server and draws Moonglow's side alone
//! (nothing on any display):
//! `cargo test -p mg-corpus-tests --release --test client_render held_items -- --ignored --nocapture --test-threads 1`.

use std::collections::HashSet;
use std::f32::consts::FRAC_PI_2;

use mg_mdl::ascii_write;
use mg_module::instances::{Placement, Placing, instance};

use super::batch8d::{as_refs, project};
use super::readings::{INVISIBLE, Reading};
use super::*;

/// The camera the script asks for, distance and pitch: Moonglow's is that
/// one, at the client's field of view ([`FOV`]) about the point
/// [`FOCUS_UNDER`] under the player's height (`docs/findings.md`, "A
/// script's `SetCameraFacing`": drawn from exactly the distance and pitch
/// given, about a point 1.25 m over the feet, read at pitch 65 and 10 and
/// 20 m, a second after entry).
const SCRIPTED: (f32, f32) = (5.5, 84.0);
const FOV: f32 = 45.0;
const FOCUS_UNDER: f32 = 0.5;
/// The player's row of appearance.2da: the client's default character, an
/// elf (`custom_body.rs`). The script logs the row it has (`MG_LOOK`), and
/// with another nothing is answered.
const PLAYER: usize = 1;

/// The height over the player's feet the camera looks at.
fn focus(game: &GameData) -> f32 {
    let height = game.table("appearance").unwrap().get_float(PLAYER, "HEIGHT").unwrap();
    height - FOCUS_UNDER
}

/// The camera as night_fog.rs fitted it at [`FIT_FOV`] (48): distance and
/// pitch. Not the client's (findings, as above): a control.
const FITTED: (f32, f32) = (5.0, 84.0);

/// Moonglow's camera of each station.
fn cameras_of(turn: f32, fov: f32, focus: f32, distance: f32, pitch: f32) -> Vec<Camera> {
    (STATIONS.iter())
        .map(|(at, way)| camera_facing(*at, 90.0 * way + turn, fov, focus, distance, pitch))
        .collect()
}

const SIZE: (u32, u32) = (1024, 768);

/// Where the player stands for each station's pictures and which way the
/// camera looks (1 north, -1 south): the men; the riders; the goblin and
/// the tanarukk; the stinger and the bodaks; the see-through placeables
/// ([`SEE_THROUGH`]). Back to back, so that no station is in another's
/// pictures.
const STATIONS: [(Vec3, f32); 5] = [
    (Vec3::new(10.0, 22.0, 0.0), 1.0),
    (Vec3::new(30.0, 22.0, 0.0), 1.0),
    (Vec3::new(10.0, 18.0, 0.0), -1.0),
    (Vec3::new(30.0, 18.0, 0.0), -1.0),
    (Vec3::new(20.0, 18.5, 0.0), 1.0),
];

/// The placeables of the last station: the row (232 `plc_x0_vfl`, 70
/// `plc_j08`), east, north, facing, static. Each is one whose two
/// see-through meshes Moonglow draws in another order now than before
/// b78c80d6 at this facing, from the old camera (from this one: not looked
/// at yet).
const SEE_THROUGH: [(u32, f32, f32, f32, u8); 3] =
    [(232, 18.4, 20.0, 60.0, 1), (70, 20.0, 20.0, 45.0, 0), (232, 21.6, 20.0, 15.0, 0)];

/// The client's stages: the station, and whether the hands are emptied
/// (and the figures gone) by then. The goblin and the riders come first,
/// the see-through placeables last: a run that ends before them keeps the
/// rest.
const STAGES: [(usize, bool); 9] = [
    (2, false),
    (1, false),
    (0, false),
    (3, false),
    (2, true),
    (1, true),
    (0, true),
    (3, true),
    (4, false),
];
/// The stages a run must have.
const NEEDED: usize = 8;
/// Seconds from one stage to the next, and from a stage's start (the jump)
/// to its mark.
const EVERY: f32 = 26.0;
const SETTLE: f32 = 8.0;
/// Seconds from a stage's mark to its first picture.
const LAG: u64 = 7;

/// The hands' slots: the equipped item's struct id, and NWScript's number.
const RIGHT: u32 = 0x10;
const LEFT: u32 = 0x20;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Who {
    /// A nude human man holding this, or nothing.
    Man(Option<(&'static str, u32)>),
    Stinger,
    /// The controls' own: a nude dwarf holding this; the stinger holding
    /// this in place of its flail.
    Dwarf(Option<(&'static str, u32)>),
    StingerWith(&'static str),
    /// `x3_hummount001`, with its shield or without.
    Mounted(bool),
    /// The same man on foot (phenotype 0, appearance 6, no tail).
    Foot(bool),
    Goblin,
    Tanarukk,
    /// The controls' own: a bigger creature in the bodak's place.
    Ogre,
    /// `nw_bodak` with its tail (68, a horse) or with none.
    Bodak(bool),
}

/// What is read of one.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Ask {
    /// How its item's chain hangs.
    Flail,
    /// Its item has no animations: how well the camera and the body fit.
    Still,
    /// Whether the shield's green face is there.
    Shield,
    /// Nothing is to be found.
    Nothing,
    /// How high it stands, against the post.
    Figure,
    /// Whether its tail is there, against its twin's without.
    Tail,
    Twin,
}

struct Cast {
    tag: &'static str,
    station: usize,
    /// Meters to the right, and ahead of the player, as the camera sees.
    right: f32,
    ahead: f32,
    /// Faces right in the picture (its right side to the camera), else left.
    faces_right: bool,
    who: Who,
    ask: Ask,
    /// What is looked at around it, meters to the right.
    span: (f32, f32),
}

impl Cast {
    fn at(&self, right: f32) -> Vec3 {
        let (pc, way) = STATIONS[self.station];
        Vec3::new(pc.x + (self.right + right) * way, pc.y + self.ahead * way, 0.0)
    }
}

const fn cast(
    tag: &'static str,
    (station, right, ahead): (usize, f32, f32),
    faces_right: bool,
    who: Who,
    ask: Ask,
    span: (f32, f32),
) -> Cast {
    Cast { tag, station, right, ahead, faces_right, who, ask, span }
}

/// A man, the items reaching ahead of him (to the right).
const fn man(
    tag: &'static str,
    right: f32,
    item: Option<(&'static str, u32)>,
    ask: Ask,
    faces_right: bool,
) -> Cast {
    cast(tag, (0, right, 4.1), faces_right, Who::Man(item), ask, (-0.42, 0.98))
}

const CAST: [Cast; 16] = [
    man("h_flailh", -3.75, Some(("nw_wblfh001", RIGHT)), Ask::Flail, true),
    man("h_flaill", -2.35, Some(("nw_wblfl001", RIGHT)), Ask::Flail, true),
    man("h_mstar", -0.95, Some(("nw_wblms001", RIGHT)), Ask::Flail, true),
    man("h_sword", 0.45, Some(("nw_wswls001", RIGHT)), Ask::Still, true),
    man("h_shield", 1.85, Some(("nw_ashto001", LEFT)), Ask::Shield, false),
    man("h_bare", 3.25, None, Ask::Nothing, true),
    cast("h_mount", (1, -3.1, 4.9), false, Who::Mounted(true), Ask::Shield, (-1.5, 1.5)),
    cast("h_mount_off", (1, 0.1, 4.9), false, Who::Mounted(false), Ask::Nothing, (-1.5, 1.5)),
    cast("h_foot", (1, 2.4, 4.9), false, Who::Foot(true), Ask::Shield, (-0.7, 0.85)),
    cast("h_foot_off", (1, 3.9, 4.9), false, Who::Foot(false), Ask::Nothing, (-0.45, 0.6)),
    cast("h_goblin", (2, -1.4, 2.6), true, Who::Goblin, Ask::Figure, (-0.9, 0.9)),
    cast("h_tanarukk", (2, 1.5, 2.6), true, Who::Tanarukk, Ask::Figure, (-1.0, 1.0)),
    cast("h_stinger", (3, -2.9, 4.1), true, Who::Stinger, Ask::Flail, (-0.4, 1.2)),
    cast("h_bodak", (3, -0.2, 4.1), true, Who::Bodak(true), Ask::Tail, (-1.45, 1.35)),
    cast("h_bodak_off", (3, 1.8, 4.1), true, Who::Bodak(false), Ask::Twin, (-0.6, 0.6)),
    cast(
        "h_sword3",
        (3, 2.9, 4.1),
        true,
        Who::Man(Some(("nw_wswls001", RIGHT))),
        Ask::Still,
        (-0.42, 0.98),
    ),
];

fn who(tag: &str) -> &'static Cast {
    CAST.iter().find(|c| c.tag == tag).unwrap()
}

/// The post beside the goblin and the tanarukk: our own model, a box 1.5 m
/// high standing on the ground, painted magenta.
const POST: f32 = 1.5;
const POST_AT: Cast =
    cast("post", (2, 0.0, 2.6), true, Who::Man(None), Ask::Nothing, (-0.25, 0.25));

fn post_mdl() -> String {
    let node = super::part_textures::box_node(
        "mg_post",
        "mg_post_box",
        "w_metal_tex",
        [-0.06, -0.06, 0.0],
        [0.06, 0.06, POST],
    );
    format!(
        "newmodel mg_post\nsetsupermodel mg_post NULL\nclassification character\n\
         setanimationscale 1\nbeginmodelgeom mg_post\nnode dummy mg_post\n  parent NULL\n\
         endnode\n{node}endmodelgeom mg_post\ndonemodel mg_post\n"
    )
}

/// The references: flat cyan cards facing the camera, [`CARD`] m wide and
/// high, six at each station, known by where they stand: over the figures'
/// heads, near and far, and on the ground before their feet. Each station
/// has its own pattern, so that a picture of another station (the window's
/// picture lags) is none of this one's.
const CARD: f32 = 0.24;
const CARD_COLOR: [u8; 3] = [0, 255, 255];
/// How far from its place a card is looked for, how far off it may be
/// (pixels), and how many must be seen in a picture.
const REACH: f32 = 24.0;
const CARD_OFF: f32 = 2.0;
const CARDS_SEEN: usize = 4;

/// A station's cards: meters to the right and ahead of the player, and up.
fn cards(station: usize) -> [Vec3; 6] {
    let k = station as f32;
    let high = (2.3 + 0.15 * k, 3.0, 3.2 - 0.07 * k);
    let far = (1.0 + 0.1 * k, 8.0, 4.3 - 0.1 * k);
    let low = (2.2 + 0.13 * k, 1.3, 0.14);
    [high, far, low]
        .map(|(x, y, z)| [Vec3::new(-x, y, z), Vec3::new(x, y, z)])
        .concat()
        .try_into()
        .unwrap()
}

/// A card's place in the world.
fn card_at(station: usize, card: Vec3) -> Vec3 {
    let (pc, way) = STATIONS[station];
    Vec3::new(pc.x + card.x * way, pc.y + card.y * way, card.z)
}

/// A card's corners in a station's picture.
fn card_corners(camera: &Camera, at: Vec3) -> [(f32, f32); 4] {
    let h = CARD / 2.0;
    [(-h, -h), (h, -h), (h, h), (-h, h)]
        .map(|(x, z)| project(camera, at + Vec3::new(x, 0.0, z), SIZE.0, SIZE.1))
}

/// The middle and the area of a polygon.
fn centroid(p: &[(f32, f32)]) -> ((f32, f32), f32) {
    let (mut x, mut y, mut a) = (0.0, 0.0, 0.0);
    let o = p[0];
    for i in 0..p.len() {
        let (p, q) = (p[i], p[(i + 1) % p.len()]);
        let (p, q) = ((p.0 - o.0, p.1 - o.1), (q.0 - o.0, q.1 - o.1));
        let c = p.0 * q.1 - q.0 * p.1;
        a += c / 2.0;
        x += (p.0 + q.0) * c / 6.0;
        y += (p.1 + q.1) * c / 6.0;
    }
    ((o.0 + x / a, o.1 + y / a), a.abs())
}

/// Whether a pixel is a card's.
fn cyan(p: &[u8]) -> bool {
    let [r, g, b] = [p[0], p[1], p[2]].map(i32::from);
    g - r >= 40 && b - r >= 40
}

/// How far a station's cards are in a picture from where the camera has
/// them, each: `None` where one isn't seen (under half its pixels, or over
/// half as many again, within [`REACH`]).
fn cards_off(img: &Rgba, camera: &Camera, station: usize) -> [Option<f32>; 6] {
    cards(station).map(|card| {
        let corners = card_corners(camera, card_at(station, card));
        let ((x, y), area) = centroid(&corners);
        let edge = |v: fn(&(f32, f32)) -> f32, sign: f32| {
            corners.iter().map(|c| v(c) * sign).fold(f32::MIN, f32::max) * sign + REACH * sign
        };
        let (w, h) = (img.width as f32, img.height as f32);
        let x0 = edge(|c| c.0, -1.0).clamp(0.0, w) as usize;
        let x1 = edge(|c| c.0, 1.0).clamp(0.0, w) as usize;
        let y0 = edge(|c| c.1, -1.0).clamp(0.0, h) as usize;
        let y1 = edge(|c| c.1, 1.0).clamp(0.0, h) as usize;
        let (mut sx, mut sy, mut n) = (0.0, 0.0, 0.0f32);
        for py in y0..y1 {
            for px in x0..x1 {
                let i = (py * img.width as usize + px) * 4;
                if cyan(&img.data[i..i + 3]) {
                    (sx, sy, n) = (sx + px as f32 + 0.5, sy + py as f32 + 0.5, n + 1.0);
                }
            }
        }
        (n >= area / 2.0 && n <= area * 1.5).then(|| (sx / n - x).hypot(sy / n - y))
    })
}

/// Why a station's pictures are not from the camera asked, if they are not:
/// in every one of them four cards or more are seen, and each that is seen
/// is within two pixels of its place.
fn not_the_camera(what: &str, p: &Pictures, cameras: &[Camera], station: usize) -> Option<String> {
    if p.row != Some(PLAYER) {
        return Some(format!("the player's appearance is {:?}, not row {PLAYER}", p.row));
    }
    let mut why = None;
    let none = Vec::new();
    let bare = p.bare.get(station).unwrap_or(&none);
    let shots = p.with[station].iter().map(|i| (i, "with")).chain(bare.iter().map(|i| (i, "bare")));
    let (mut worst, mut fewest, mut pictures) = ([0.0f32; 6], 6, 0);
    for (k, (img, set)) in shots.enumerate() {
        let off = cards_off(img, &cameras[station], station);
        let seen: Vec<f32> = off.iter().flatten().copied().collect();
        let most = seen.iter().copied().fold(0.0, f32::max);
        (fewest, pictures) = (fewest.min(seen.len()), pictures + 1);
        for (w, o) in worst.iter_mut().zip(off) {
            *w = w.max(o.unwrap_or(f32::INFINITY));
        }
        if why.is_none() && seen.len() < CARDS_SEEN {
            why = Some(format!("{set} picture {k}: {} of 6 cards seen", seen.len()));
        } else if why.is_none() && most > CARD_OFF {
            why = Some(format!("{set} picture {k}: a card is {most:.1} px off"));
        }
    }
    eprintln!(
        "CARDS ({what}) station {station}: {pictures} pictures, {fewest} cards seen at least, off \
         by {worst:.2?} px at most: {}",
        why.as_deref().unwrap_or("the camera asked")
    );
    if pictures == 0 { Some("no pictures".into()) } else { why }
}

/// A stage's pictures.
fn stage_of(p: &Pictures, k: usize) -> Option<&Vec<Rgba>> {
    let (station, bare) = *STAGES.get(k)?;
    if bare { p.bare.get(station) } else { p.with.get(station) }
}

/// The lag doctored: each one picture of each stage in turn, and all of
/// them, replaced by the stage before's and by the one's after it. What
/// the cards let by, by name (nothing should be).
fn lagged(p: &Pictures, cameras: &[Camera]) -> Vec<String> {
    let mut let_by = Vec::new();
    for (k, &(station, bare)) in STAGES.iter().enumerate() {
        for j in [k.wrapping_sub(1), k + 1] {
            let Some(stale) = stage_of(p, j) else { continue };
            let n = stage_of(p, k).unwrap().len();
            for i in 0..=n {
                let mut one = Pictures {
                    with: vec![Vec::new(); STATIONS.len()],
                    bare: vec![Vec::new(); STATIONS.len()],
                    hands: Hands::new(),
                    row: p.row,
                };
                one.with[station] = p.with[station].clone();
                one.bare[station] = p.bare.get(station).cloned().unwrap_or_default();
                let shots = if bare { &mut one.bare[station] } else { &mut one.with[station] };
                for (x, shot) in shots.iter_mut().enumerate().filter(|(x, _)| *x == i || i == n) {
                    *shot = stale[x].clone();
                }
                let what = format!("lag: stage {} for {}, {i} of {n}", j + 1, k + 1);
                match not_the_camera(&what, &one, cameras, station) {
                    Some(why) => eprintln!("LAG ({what}) station {station}: {why}"),
                    None => let_by.push(what),
                }
            }
        }
    }
    let_by
}

/// The answer of a station whose pictures are from another camera.
const NOT_ASKED: &str = "can't tell: not the camera asked";

fn card_mdl() -> String {
    let h = CARD / 2.0;
    format!(
        "newmodel mg_card\nsetsupermodel mg_card NULL\nclassification character\n\
         setanimationscale 1\nbeginmodelgeom mg_card\nnode dummy mg_card\n  parent NULL\n\
         endnode\nnode trimesh mg_card_flat\n  parent mg_card\n  ambient 1 1 1\n  diffuse 1 1 1\n  \
         specular 0 0 0\n  shininess 1\n  bitmap mg_card_tex\n  render 1\n  shadow 0\n  verts 4\n    \
         -{h} 0 -{h}\n    {h} 0 -{h}\n    {h} 0 {h}\n    -{h} 0 {h}\n  tverts 1\n    0.5 0.5 0\n  \
         faces 4\n    0 1 2 1 0 0 0 0\n    0 2 3 1 0 0 0 0\n    0 2 1 1 0 0 0 0\n    \
         0 3 2 1 0 0 0 0\nendnode\nendmodelgeom mg_card\ndonemodel mg_card\n"
    )
}

/// The painted textures: every metal part is magenta, the tower shield's
/// face green (unlike a man, a horse, a stinger or the room).
fn paint() -> Files {
    let flat = super::part_textures::flat_tga;
    vec![
        ("w_metal_tex.tga".into(), flat(8, 8, [255, 0, 255])),
        // (The game's has an environment map.)
        ("w_metal_tex.txi".into(), b"\n".to_vec()),
        ("ashto_011.tga".into(), flat(8, 8, [0, 255, 0])),
        ("mg_card_tex.tga".into(), flat(8, 8, CARD_COLOR)),
    ]
}

/// Override files.
type Files = Vec<(String, Vec<u8>)>;

/// The heavy flail's head, from which the light flail's and the
/// morningstar's inherit their animations: at rest (none of its
/// animations), or its `default` replaced by its `1hreadyr`, which swings.
fn head(game: &GameData, default: Option<&str>) -> Vec<u8> {
    let data = game.resman.get_named("wblfh_t_011", ResType::MDL).unwrap();
    let mut m = Model::read(&data).unwrap();
    m.animations.retain(|a| default == Some(a.name.as_str()));
    for a in &mut m.animations {
        a.name = "default".into();
    }
    assert_eq!(m.animations.len(), usize::from(default.is_some()));
    ascii_write::to_ascii(&m, &Default::default()).into_bytes()
}

/// A model of the game's at `setanimationscale` 1 (the creature's own scale
/// alone, where the chain's other links are not 1).
fn unscaled(game: &GameData, name: &str) -> (String, Vec<u8>) {
    let mut m = Model::read(&game.resman.get_named(name, ResType::MDL).unwrap()).unwrap();
    m.animation_scale = 1.0;
    (format!("{name}.mdl"), ascii_write::to_ascii(&m, &Default::default()).into_bytes())
}

/// A model of the game's with a node it has not.
fn with_node(game: &GameData, name: &str, node: &str, at: &str) -> (String, Vec<u8>) {
    let m = Model::read(&game.resman.get_named(name, ResType::MDL).unwrap()).unwrap();
    assert!(m.node(node).is_none(), "{name} has {node}");
    let text = ascii_write::to_ascii(&m, &Default::default());
    let end = text.to_ascii_lowercase().find("endmodelgeom").unwrap();
    let text = format!("{}node dummy {node}\n{at}endnode\n{}", &text[..end], &text[end..]);
    (format!("{name}.mdl"), text.into_bytes())
}

/// A model of the game's with a node of it under another parent.
fn reparented(game: &GameData, name: &str, node: &str, parent: &str) -> (String, Vec<u8>) {
    let m = Model::read(&game.resman.get_named(name, ResType::MDL).unwrap()).unwrap();
    let mut out = String::new();
    let mut inside = 0;
    for line in ascii_write::to_ascii(&m, &Default::default()).lines() {
        let words: Vec<String> = line.split_whitespace().map(str::to_ascii_lowercase).collect();
        if words.len() == 3 && words[0] == "node" {
            inside = if words[2] == node { inside + 1 } else { 0 };
        }
        if inside == 1 && words.first().is_some_and(|w| w == "parent") {
            out += &format!("  parent {parent}\n");
            inside = 2;
        } else {
            out += line;
            out.push('\n');
        }
    }
    assert!(inside > 0 || out.contains(&format!("  parent {parent}\n")));
    (format!("{name}.mdl"), out.into_bytes())
}

/// The area with these creatures and see-through placeables, and the same
/// emptied (`base` has the post alone).
fn scene(
    r: &mut Reading,
    base: &Gff,
    who: &dyn Fn(&Cast) -> Who,
    places: &[(u32, f32, f32, f32, u8)],
) -> (Gff, Gff) {
    r.git = base.clone();
    let list = creatures(&r.game, true, who);
    r.git.root.set("Creature List", Value::List(list));
    let bare = r.git.clone();
    let list = creatures(&r.game, false, who);
    r.git.root.set("Creature List", Value::List(list));
    for &(row, x, y, facing, fixed) in places {
        let fields = [("Static", Value::Byte(fixed)), ("Useable", Value::Byte(0))];
        r.place(row, [x, y, 0.0], facing, &fields);
    }
    (r.git.clone(), bare)
}

/// What stands in each place in the controls: something else than what is
/// read there. First a wrong item, the shield on the head (by its models)
/// and a man for each creature; then another creature, its flail at rest
/// (by its models), the shield on a figure that is not the one.
fn wrong_item(c: &Cast) -> Who {
    match c.tag {
        "h_flailh" | "h_flaill" | "h_mstar" => Who::Man(Some(("nw_wblml001", RIGHT))),
        "h_stinger" => Who::StingerWith("nw_wswls001"),
        "h_goblin" | "h_tanarukk" | "h_bodak" => Who::Man(None),
        _ => c.who,
    }
}

fn wrong_creature(c: &Cast) -> Who {
    match (c.tag, c.who) {
        ("h_flailh" | "h_flaill" | "h_mstar" | "h_shield", Who::Man(held)) => Who::Dwarf(held),
        ("h_stinger", _) => Who::Man(Some(("nw_wblfh001", RIGHT))),
        ("h_mount", _) => Who::Foot(true),
        ("h_foot", _) => Who::Mounted(true),
        ("h_goblin", _) => Who::Tanarukk,
        ("h_tanarukk", _) => Who::Goblin,
        ("h_bodak", _) => Who::Tanarukk,
        _ => c.who,
    }
}

/// The answers that say what the measure knows: an item's shape and place,
/// not whose hand or arm it is in.
const AT_REST: &str = "the item is at rest in its place (whose hand holds it is not measured)";

fn drawn_as(place: &str) -> String {
    format!("the shield is drawn as {place} (whose arm holds it is not measured)")
}

/// The controls whose answer is true: the dwarf's flails are at rest, and
/// his shield is on his arm.
const TRUE: [(&str, &str); 4] = [
    ("wrong creature", "h_flailh"),
    ("wrong creature", "h_flaill"),
    ("wrong creature", "h_mstar"),
    ("wrong creature", "h_shield"),
];

/// The controls that read as an answer and should not, that answer, and
/// why. One that reads otherwise, or that no control asks for, fails the
/// test.
const KNOWN: [(&str, &str, &str, &str); 2] = [
    (
        "post 0.2 m nearer",
        "h_goblin",
        "the chain's scale",
        "a post 0.2 m nearer moves a height by 0.046 m at most",
    ),
    (
        "post 0.2 m nearer",
        "h_tanarukk",
        "the chain's scale",
        "a post 0.2 m nearer moves a height by 0.046 m at most",
    ),
];

/// Where a rider's shield may hang, for Moonglow's other pictures (the
/// first as `pmh0`'s `lforearm` hangs), and a bodak's tail (as `pmh0`'s
/// `tail`, or on the ground).
const ON_FOREARM: &str =
    "  parent lforearm_g\n  position -0.0301827 0 -0.187034\n  orientation 0 -1 0 -0.069811\n";
const IN_HAND: &str = "  parent lhand\n  position 0 0 0\n  orientation 0 0 0 0\n";
const ON_HORSE: &str = "  parent lforearm_h\n  position 0 0 0\n  orientation 0 0 0 0\n";
const ON_GROUND: &str = "  parent pmh3\n  position 0 0 0\n  orientation 0 0 0 0\n";
const TAIL_HIP: &str =
    "  parent pelvis_g\n  position 0.000507 -0.168357 -0.179517\n  orientation 0 0 0 0\n";
const TAIL_ROOT: &str = "  parent c_Bodak\n  position 0 0 0\n  orientation 0 0 0 0\n";

/// The game with the painted textures and `extra` in a user directory of
/// Moonglow's own (never the client's).
fn game_with(dir: &Path, name: &str, extra: &[(String, Vec<u8>)]) -> GameData {
    let user = dir.join(format!("moonglow_{name}"));
    std::fs::create_dir_all(user.join("override")).unwrap();
    let post = [
        ("mg_post.mdl".to_string(), post_mdl().into_bytes()),
        ("mg_card.mdl".to_string(), card_mdl().into_bytes()),
    ];
    for (file, data) in paint().iter().chain(&post).chain(extra) {
        std::fs::write(user.join("override").join(file), data).unwrap();
    }
    GameData::open(&GameInstall::new(mg_testkit::nwn_root().unwrap(), Some(user), "en")).unwrap()
}

/// The script's functions: what each creature holds, the hands emptied,
/// the player sent to a station.
const FUNCTIONS: &str = r#"
void Log(string s) { WriteTimestampedLogEntry(s); }
void Holds(string when)
{
    object area = GetArea(GetObjectByTag("h_bare"));
    object o = GetFirstObjectInArea(area);
    while (GetIsObjectValid(o))
    {
        if (GetObjectType(o) == OBJECT_TYPE_CREATURE && GetStringLeft(GetTag(o), 2) == "h_")
        {
            string s;
            int i;
            for (i = 0; i < NUM_INVENTORY_SLOTS; i++)
            {
                object it = GetItemInSlot(i, o);
                if (GetIsObjectValid(it)) s += " " + IntToString(i) + "=" + GetResRef(it);
            }
            object bag = GetFirstItemInInventory(o);
            while (GetIsObjectValid(bag)) { s += " bag=" + GetResRef(bag); bag = GetNextItemInInventory(o); }
            Log("MG_HOLDS " + when + " " + GetTag(o) + " phenotype=" + IntToString(GetPhenoType(o))
                + " appearance=" + IntToString(GetAppearanceType(o)) + " tail=" + IntToString(GetCreatureTailType(o)) + " z=" + FloatToString(GetPosition(o).z, 0, 2)
                + " combat=" + IntToString(GetIsInCombat(o)) + " action=" + IntToString(GetCurrentAction(o)) + ":" + s);
        }
        o = GetNextObjectInArea(area);
    }
}
void Empty(string tag)
{
    object o = GetObjectByTag(tag);
    DestroyObject(GetItemInSlot(INVENTORY_SLOT_RIGHTHAND, o));
    DestroyObject(GetItemInSlot(INVENTORY_SLOT_LEFTHAND, o));
}
void Gone(string tag) { DestroyObject(GetObjectByTag(tag)); }
"#;

/// Whether the creature itself is the difference of the pictures (else
/// what it holds).
fn goes(c: &Cast) -> bool {
    matches!(c.ask, Ask::Figure | Ask::Tail | Ask::Twin)
}

fn empty_all() -> String {
    (CAST.iter())
        .map(|c| format!("    {}(\"{}\");\n", if goes(c) { "Gone" } else { "Empty" }, c.tag))
        .collect()
}

/// The private server's script: what each holds as the module loads, six
/// seconds later, and with the hands emptied.
fn load_script() -> String {
    format!(
        "{FUNCTIONS}\nvoid EmptyAll()\n{{\n{}}}\nvoid Done()\n{{\n    Log(\"MG_DONE\");\n    int i;\n    \
         for (i = 0; i < 2000; i++) Log(\"MG_PAD ......................................\");\n}}\n\
         void main()\n{{\n    Holds(\"load\");\n    DelayCommand(6.0, Holds(\"later\"));\n    \
         DelayCommand(7.0, EmptyAll());\n    DelayCommand(10.0, Holds(\"emptied\"));\n    \
         DelayCommand(11.0, Done());\n}}\n",
        empty_all()
    )
}

/// The client's script: [`STAGES`], `MG_STAGE` in the log as each can be
/// pictured; the hands emptied halfway.
fn enter_script() -> String {
    let (d, p) = SCRIPTED;
    let mut steps = String::new();
    for (k, (s, _)) in STAGES.iter().enumerate() {
        let (at, way) = STATIONS[*s];
        let t = 1.0 + EVERY * k as f32;
        steps += &format!(
            "    DelayCommand({t:.1}, Go(pc, Vector({:.1}, {:.1}, 0.0), {:.1}));\n    \
             DelayCommand({:.1}, Stage(pc, {}));\n",
            at.x,
            at.y,
            if way > 0.0 { 90.0 } else { 270.0 },
            t + SETTLE,
            k + 1
        );
        if STAGES.get(k + 1).is_some_and(|n| n.1) && !STAGES[k].1 {
            steps += &format!("    DelayCommand({:.1}, EmptyAll());\n", t + EVERY - 1.0);
        }
    }
    format!(
        "{FUNCTIONS}\nvoid EmptyAll()\n{{\n{}}}\n\
         void Lock(object pc, int n)\n{{\n    LockCameraDirection(pc, n);\n    \
         LockCameraPitch(pc, n);\n    LockCameraDistance(pc, n);\n}}\n\
         void Go(object pc, vector v, float f)\n{{\n    AssignCommand(pc, ClearAllActions());\n    \
         AssignCommand(pc, JumpToLocation(Location(GetArea(pc), v, 90.0)));\n    \
         DelayCommand(1.5, Lock(pc, FALSE));\n    \
         DelayCommand(2.0, AssignCommand(pc, SetCameraFacing(f, {d:.1}, {p:.1}, \
         CAMERA_TRANSITION_TYPE_SNAP)));\n    DelayCommand(3.0, Lock(pc, TRUE));\n}}\n\
         void Stage(object pc, int n)\n{{\n    vector v = GetPosition(pc);\n    \
         Holds(\"stage\" + IntToString(n));\n    \
         Log(\"MG_PC \" + FloatToString(v.x, 0, 3) + \" \" + FloatToString(v.y, 0, 3) + \" \" + \
         FloatToString(v.z, 0, 3));\n    Log(\"MG_LOOK \" + \
         IntToString(GetAppearanceType(pc)));\n    Log(\"MG_STAGE \" + IntToString(n));\n}}\n\
         void main()\n{{\n    object pc = GetEnteringObject();\n    if (!GetIsPC(pc)) return;\n    \
         {INVISIBLE}\n{steps}}}\n",
        empty_all(),
    )
}

/// The creatures, their hands empty where `bare` (their scripts off and
/// all of one peaceful faction: nobody takes a fighting stance).
///
/// `who`: what stands in each place (the controls put something else there).
fn creatures(game: &GameData, bare: bool, who: &dyn Fn(&Cast) -> Who) -> Vec<mg_gff::Struct> {
    let read = |name: &str, t| Gff::read(&game.resman.get_named(name, t).unwrap()).unwrap();
    let item = |r: ResRef| Some(read(r.as_str()?, ResType::UTI).root);
    let placing = Placing { game, item: &item };
    let equipped = |slot: u32, resref: &str| {
        let mut e = mg_gff::Struct::new(slot);
        e.set("EquippedRes", Value::resref(ResRef::from_str(resref).unwrap()));
        e
    };
    (CAST.iter())
        .filter(|c| !(bare && goes(c)))
        .map(|cast| {
            let who = who(cast);
            let mut c = match who {
                Who::Man(_) | Who::Dwarf(_) => read("nw_commale", ResType::UTC).root,
                Who::Stinger | Who::StingerWith(_) => read("x0_stinger", ResType::UTC).root,
                Who::Mounted(_) | Who::Foot(_) => read("x3_hummount001", ResType::UTC).root,
                Who::Goblin => read("nw_goblinb", ResType::UTC).root,
                Who::Tanarukk => read("db_tanarukk", ResType::UTC).root,
                Who::Ogre => read("nw_ogre01", ResType::UTC).root,
                Who::Bodak(_) => read("nw_bodak", ResType::UTC).root,
            };
            let mut worn = c.list("Equip_ItemList").unwrap_or(&[]).to_vec();
            match who {
                Who::Man(held) | Who::Dwarf(held) => {
                    let race = if matches!(who, Who::Dwarf(_)) { 0u8 } else { 6 };
                    for f in mg_preview::CreatureLook::new(race.into()).to_utc().fields {
                        c.set(&f.label.to_string_lossy(), f.value);
                    }
                    c.set("Race", Value::Byte(race));
                    worn = held.iter().map(|(r, slot)| equipped(*slot, r)).collect();
                    // (The tower shield's proficiency and the three of
                    // weapons, or the game takes the item off.)
                    let feats = [32u16, 44, 45, 46].map(|f| {
                        let mut e = mg_gff::Struct::new(1);
                        e.set("Feat", Value::Word(f));
                        e
                    });
                    c.set("FeatList", Value::List(feats.to_vec()));
                }
                Who::Mounted(shield) | Who::Foot(shield) => {
                    if !shield {
                        worn.retain(|e| e.id != LEFT);
                    }
                    if matches!(who, Who::Foot(_)) {
                        c.set("Phenotype", Value::Int(0));
                        c.set("Appearance_Type", Value::Word(6));
                        c.set("Tail", Value::Byte(0));
                        c.set("Tail_New", Value::Dword(0));
                    }
                }
                // (What they hold hides them, and is not what is read.)
                Who::Goblin | Who::Tanarukk | Who::Ogre | Who::Bodak(true) => worn.clear(),
                Who::Bodak(false) => {
                    worn.clear();
                    c.set("Tail", Value::Byte(0));
                    c.set("Tail_New", Value::Dword(0));
                }
                Who::Stinger => {}
                Who::StingerWith(item) => {
                    worn.retain(|e| e.id != RIGHT);
                    worn.push(equipped(RIGHT, item));
                }
            }
            for e in &worn {
                let resref = e.resref("EquippedRes").unwrap();
                let problem = game.wear_problem(&c, &item(resref).unwrap());
                assert!(problem.is_none(), "{} may not wear {resref:?}: {problem:?}", cast.tag);
            }
            if bare {
                worn.retain(|e| e.id != RIGHT && e.id != LEFT);
            }
            c.set("Equip_ItemList", Value::List(worn));
            c.set("ItemList", Value::List(Vec::new()));
            c.set("Tag", Value::String(cast.tag.as_bytes().to_vec()));
            c.set("FactionID", Value::Word(2));
            let scripts: Vec<String> = (c.fields.iter())
                .map(|f| f.label.to_string_lossy())
                .filter(|l| l.starts_with("Script"))
                .collect();
            for label in scripts {
                c.set(&label, Value::resref(ResRef::EMPTY));
            }
            // (A model's +Y is its front.)
            let side = if cast.faces_right { -FRAC_PI_2 } else { FRAC_PI_2 };
            let rotation = side * STATIONS[cast.station].1;
            let at = Placement { position: cast.at(0.0).to_array(), rotation };
            instance(&placing, ResType::UTC, &c, at, &[]).unwrap()
        })
        .collect()
}

// ---------------------------------------------------------------------------
// The measure.

/// The painted pixels a creature's item covers.
type Mask = HashSet<(i32, i32)>;

/// Whether a pixel is painted: magenta, or green.
fn painted(p: &[u8], green: bool) -> bool {
    let [r, g, b] = [p[0], p[1], p[2]].map(i32::from);
    if green { g - r >= 40 && g - b >= 40 } else { r - g >= 40 && b - g >= 40 }
}

/// What is looked at around a creature: its place, between its neighbors',
/// clear of the game's GUI.
fn around(c: &Cast, camera: &Camera) -> [i32; 4] {
    let (w, h) = SIZE;
    let x = |dx: f32| project(camera, c.at(dx), w, h).0 as i32;
    let (w, h) = (w as i32, h as i32);
    [x(c.span.0).max(w / 10), x(c.span.1).min(w * 9 / 10), h / 10, h * 7 / 10]
}

/// A creature's item pixels: painted in the picture with the item and not
/// in the one without (a difference of the two that a body's motion between
/// them doesn't come into: no body, horse or room is painted).
fn item_pixels(with: &Rgba, bare: &Rgba, [x0, x1, y0, y1]: [i32; 4], green: bool) -> Mask {
    let at = |img: &Rgba, x: i32, y: i32| {
        let i = (y as usize * img.width as usize + x as usize) * 4;
        painted(&img.data[i..i + 3], green)
    };
    (y0..y1)
        .flat_map(|y| (x0..x1).map(move |x| (x, y)))
        .filter(|&(x, y)| at(with, x, y) && !at(bare, x, y))
        .collect()
}

/// The plain difference of two pictures (any channel over 24), for the
/// record: how much of it is the body's motion.
fn plain_difference(a: &Rgba, b: &Rgba, [x0, x1, y0, y1]: [i32; 4]) -> Mask {
    (y0..y1)
        .flat_map(|y| (x0..x1).map(move |x| (x, y)))
        .filter(|&(x, y)| {
            let i = (y as usize * a.width as usize + x as usize) * 4;
            (0..3).any(|c| a.data[i + c].abs_diff(b.data[i + c]) > 24)
        })
        .collect()
}

/// The first and last row (the top edge of the first, the bottom edge of
/// the last) with three or more of a mask's pixels.
fn rows(m: &Mask) -> Option<(f32, f32)> {
    let mut n = HashMap::new();
    for (_, y) in m {
        *n.entry(*y).or_insert(0) += 1;
    }
    let y: Vec<i32> = n.into_iter().filter(|(_, n)| *n >= 3).map(|(y, _)| y).collect();
    Some((*y.iter().min()? as f32, *y.iter().max()? as f32 + 1.0))
}

/// The post's pixels.
fn post_pixels(img: &Rgba, camera: &Camera) -> Mask {
    let [x0, x1, y0, y1] = around(&POST_AT, camera);
    (y0..y1)
        .flat_map(|y| (x0..x1).map(move |x| (x, y)))
        .filter(|&(x, y)| {
            let i = (y as usize * img.width as usize + x as usize) * 4;
            painted(&img.data[i..i + 3], false)
        })
        .collect()
}

/// How far a body moves: the most unpainted pixels of it that differ
/// between any of Moonglow's pictures through the idle; and the pictures
/// of `seen` in which it moved no further (by a third and 100 pixels: the
/// rest show a fidget, another animation than the idle `pause1`).
fn still_enough(seen: &Pictures, own: &Pictures, c: &Cast, camera: &Camera) -> Vec<usize> {
    let moved = |a: &Rgba, b: &Rgba| {
        let unpainted = |img: &Rgba, (x, y): (i32, i32)| {
            let i = (y as usize * img.width as usize + x as usize) * 4;
            !painted(&img.data[i..i + 3], false) && !painted(&img.data[i..i + 3], true)
        };
        let d = plain_difference(a, b, around(c, camera));
        d.into_iter().filter(|p| unpainted(a, *p) && unpainted(b, *p)).count()
    };
    let (with, bare) = (&own.with[c.station], &own.bare[c.station]);
    let most = with.iter().flat_map(|a| bare.iter().map(move |b| moved(a, b))).max().unwrap_or(0);
    let counts: Vec<usize> =
        seen.with[c.station].iter().map(|a| moved(a, &seen.bare[c.station][0])).collect();
    eprintln!("{}: the body's motion {counts:?} (Moonglow's idle at most {most})", c.tag);
    (0..counts.len()).filter(|&i| counts[i] <= most * 4 / 3 + 100).collect()
}

/// A figure's feet and top, meters above the post's foot by the post's own
/// height in the same picture: medians of the pictures'; and the least
/// pixels it has.
fn heights(p: &Pictures, c: &Cast, cameras: &[Camera]) -> Option<(f32, f32, usize)> {
    let camera = &cameras[c.station];
    let bare = &p.bare[c.station][0];
    let mut feet = Vec::new();
    let mut tops = Vec::new();
    let mut least = usize::MAX;
    for img in &p.with[c.station] {
        let post = post_pixels(img, camera);
        let (top, foot) = rows(&post)?;
        let figure = plain_difference(img, bare, around(c, camera));
        least = least.min(figure.len());
        let (a, b) = rows(&figure)?;
        let meter = (foot - top) / POST;
        feet.push((foot - b) / meter);
        tops.push((foot - a) / meter);
    }
    Some((median(feet), median(tops), least))
}

/// How alike two items' pixels are, over the pixels of both: the share of
/// the union that both have, the second moved by `(dx, dy)`.
fn overlap(a: &Mask, b: &Mask, (dx, dy): (i32, i32)) -> f32 {
    let both = b.iter().filter(|(x, y)| a.contains(&(x + dx, y + dy))).count();
    both as f32 / (a.len() + b.len() - both).max(1) as f32
}

/// [`overlap`], the second moved by what fits best, up to [`SHIFT`] pixels
/// each way (the camera's fit, the body's sway).
fn best(a: &Mask, b: &Mask) -> f32 {
    if a.is_empty() || b.is_empty() {
        return 0.0;
    }
    (-SHIFT..=SHIFT)
        .flat_map(|dy| (-SHIFT..=SHIFT).map(move |dx| (dx, dy)))
        .map(|d| overlap(a, b, d))
        .fold(0.0, f32::max)
}
const SHIFT: i32 = 8;

/// How far `b` is moved to fit `a` best, looked for well past [`SHIFT`], and
/// how well it fits there.
fn shift(a: &Mask, b: &Mask) -> (f32, (i32, i32)) {
    let mut best = (0.0, (0, 0));
    for dy in -3 * SHIFT..=3 * SHIFT {
        for dx in -3 * SHIFT..=3 * SHIFT {
            let o = overlap(a, b, (dx, dy));
            if o > best.0 {
                best = (o, (dx, dy));
            }
        }
    }
    best
}

/// A body's own pixels against the empty sky: in `rows` down to `to`, unlike
/// the sky's color (the corner's) by over 40 and not painted.
fn body_pixels(img: &Rgba, [x0, x1, y0, _]: [i32; 4], to: i32) -> Mask {
    let at = |x: i32, y: i32| {
        let i = (y as usize * img.width as usize + x as usize) * 4;
        &img.data[i..i + 3]
    };
    let sky = at(x0, y0).to_vec();
    (y0..to)
        .flat_map(|y| (x0..x1).map(move |x| (x, y)))
        .filter(|&(x, y)| {
            let p = at(x, y);
            (0..3).any(|k| p[k].abs_diff(sky[k]) > 40)
                && !painted(p, false)
                && !painted(p, true)
                && !cyan(p)
        })
        .collect()
}

/// A station's pictures moved by `(dx, dy)` (its edges carried on).
fn moved_by(img: &Rgba, (dx, dy): (i32, i32)) -> Rgba {
    let mut out = img.clone();
    let (w, h) = (img.width as i32, img.height as i32);
    for y in 0..h {
        for x in 0..w {
            let (fx, fy) = ((x - dx).clamp(0, w - 1), (y - dy).clamp(0, h - 1));
            let (to, from) = ((y * w + x) as usize * 4, (fy * w + fx) as usize * 4);
            out.data[to..to + 4].copy_from_slice(&img.data[from..from + 4]);
        }
    }
    out
}

/// A mask's mean color in a picture.
fn mean_color(img: &Rgba, m: &Mask) -> [f32; 3] {
    let mut sum = [0.0; 3];
    for (x, y) in m {
        let i = (*y as usize * img.width as usize + *x as usize) * 4;
        for k in 0..3 {
            sum[k] += f32::from(img.data[i + k]);
        }
    }
    sum.map(|v| v / m.len().max(1) as f32)
}

/// The pixels below which nothing is said: an item's in a picture, and
/// those that only one of the two poses has.
const LEAST: usize = 120;
const LEAST_TELLING: usize = 80;
/// The shield is there with this many green pixels, not with this few.
const SHIELD: usize = 150;
const NO_SHIELD: usize = 10;

fn median(mut v: Vec<f32>) -> f32 {
    v.sort_by(f32::total_cmp);
    v.get(v.len() / 2).copied().unwrap_or(0.0)
}

/// One creature's item in a set of pictures, each against the picture with
/// the hands empty; and the two of Moonglow's it is held to.
struct Ours {
    own: Vec<Mask>,
    rest: Vec<Mask>,
}

/// A flail's numbers: how like Moonglow's own pose and rest the pictures
/// are (medians of each picture's best over the idle's phases), and how
/// like each other they are (the least of any two).
struct Numbers {
    pixels: usize,
    telling: usize,
    own: f32,
    rest: f32,
    /// How like each other Moonglow's two poses are (the most of any
    /// phases).
    apart: f32,
    steady: f32,
}

fn numbers(seen: &[Mask], ours: &Ours) -> Numbers {
    let like = |m: &Mask, set: &[Mask]| set.iter().map(|o| best(m, o)).fold(0.0, f32::max);
    let telling = ours.own[0].symmetric_difference(&ours.rest[0]).count();
    let apart = ours.own.iter().map(|o| like(o, &ours.rest)).fold(0.0, f32::max);
    let mut steady = 1.0f32;
    for (i, a) in seen.iter().enumerate() {
        for b in &seen[i + 1..] {
            steady = steady.min(best(a, b));
        }
    }
    Numbers {
        pixels: seen.iter().map(Mask::len).min().unwrap_or(0),
        telling,
        own: median(seen.iter().map(|m| like(m, &ours.own)).collect()),
        rest: median(seen.iter().map(|m| like(m, &ours.rest)).collect()),
        apart,
        steady,
    }
}

/// A flail's answer, by the rule written before the run. `frame`: whether
/// the still item of its station is where Moonglow has it; `floor`: how
/// unlike each other Moonglow's own pictures of it are through the idle
/// (its [`Numbers::steady`]).
fn verdict(n: &Numbers, frame: bool, floor: f32) -> &'static str {
    let need = (1.0 - n.apart) / 2.0;
    if n.pixels < LEAST || n.telling < LEAST_TELLING || !frame {
        "can't tell"
    } else if n.own >= 0.6 && n.own - n.rest >= need {
        "its own pose"
    } else if n.rest >= 0.6 && n.rest - n.own >= need {
        "at rest"
    } else if n.own < 0.6 && n.rest < 0.6 && n.steady < floor - 0.1 {
        "a swing"
    } else if n.own < 0.6 && n.rest < 0.6 {
        "something else"
    } else {
        "can't tell"
    }
}

/// The idle's phases Moonglow draws (`pause1` of `a_ba` is 2 s long, X:1): the
/// masks', and others for what stands in for the client's.
const PHASES: [f32; 8] = [0.0, 0.25, 0.5, 0.75, 1.0, 1.25, 1.5, 1.75];
const STAND_IN: [f32; 8] = [0.1, 0.47, 0.84, 1.21, 1.58, 1.95, 2.32, 2.69];

/// `MG_HELD_SHADERS=own`: Moonglow's own shaders in place of the game's
/// (the Shaders switch off), to see that no answer is the shaders'. The
/// client's pictures are read against the game's alone.
fn own_shaders() -> bool {
    std::env::var("MG_HELD_SHADERS").is_ok_and(|s| s == "own")
}

/// Moonglow's pictures of a station at `times`, the game's shaders on
/// (but for [`own_shaders`]).
fn draw(
    gpu: &Gpu,
    game: &GameData,
    are: &Gff,
    git: &Gff,
    camera: &Camera,
    times: &[f32],
    to: Option<(&Path, String)>,
) -> Vec<Rgba> {
    let tileset = mg_area::tileset(game, ResRef::from_str("ttr01").unwrap()).ok();
    let model = mg_area::AreaModel::read(game, &are.root, &git.root, tileset.as_ref());
    for o in model.objects.iter().filter(|o| o.problem.is_some()) {
        eprintln!("object {:?} problem {:?}", o.kind, o.problem);
    }
    let area = mg_area::AreaScene::new(gpu, game, &model);
    let mut r = Renderer::new(gpu, wgpu::TextureFormat::Rgba8Unorm, 4);
    r.game_shaders = !own_shaders();
    (times.iter().enumerate())
        .map(|(i, &time)| {
            let view = mg_area::View { fog: false, time, ..mg_area::View::of(&model) };
            let scene = area.scene(&model, &view);
            let img = r.render_image(gpu, &game.resman, &scene, camera, SIZE.0, SIZE.1);
            if let Some((dir, name)) = &to {
                save_png(&img, &dir.join(format!("{name}_{i}.png")));
            }
            img
        })
        .collect()
}

/// What each held (the right hand, the left) at a stage, by the station,
/// whether it is the emptied one, and the tag: the client's own log.
type Hands = HashMap<(usize, bool, String), (String, String)>;

fn hands_of(who: Who) -> (String, String) {
    let (right, left) = match who {
        Who::Man(held) | Who::Dwarf(held) => match held {
            Some((item, RIGHT)) => (item, ""),
            Some((item, _)) => ("", item),
            None => ("", ""),
        },
        Who::Stinger => ("nw_wblfh001", ""),
        Who::StingerWith(item) => (item, ""),
        Who::Mounted(true) | Who::Foot(true) => ("nw_wblml001", "nw_ashto001"),
        Who::Mounted(false) | Who::Foot(false) => ("nw_wblml001", ""),
        Who::Goblin | Who::Tanarukk | Who::Ogre | Who::Bodak(_) => ("", ""),
    };
    (right.into(), left.into())
}

/// The log's lines of the stages ([`FUNCTIONS`]' `Holds`).
fn hands_in(log: &str) -> Hands {
    let mut out = Hands::new();
    for line in log.lines() {
        let Some((_, line)) = line.split_once("MG_HOLDS stage") else { continue };
        let mut words = line.split_whitespace();
        let stage = words.next().and_then(|w| w.parse::<usize>().ok());
        let Some(&(station, bare)) = stage.and_then(|k| STAGES.get(k.wrapping_sub(1))) else {
            continue;
        };
        let Some(tag) = words.next() else { continue };
        let (mut right, mut left) = (String::new(), String::new());
        for w in words {
            if let Some(item) = w.strip_prefix("4=") {
                right = item.into();
            } else if let Some(item) = w.strip_prefix("5=") {
                left = item.into();
            }
        }
        out.insert((station, bare, tag.to_string()), (right, left));
    }
    out
}

/// What a client's log says of a run in which each holds what `who` has.
fn log_of(who: &dyn Fn(&Cast) -> Who) -> String {
    let mut out = format!("[Sun] MG_LOOK {PLAYER}\n");
    for (k, (_, bare)) in STAGES.iter().enumerate() {
        for c in CAST.iter().filter(|c| !(*bare && goes(c))) {
            let (right, left) = if *bare { Default::default() } else { hands_of(who(c)) };
            out +=
                &format!("[Sun] MG_HOLDS stage{} {} phenotype=0 combat=0 action=0:", k + 1, c.tag);
            for (slot, item) in [(4, right), (5, left)] {
                if !item.is_empty() {
                    out += &format!(" {slot}={item}");
                }
            }
            out.push('\n');
        }
    }
    out
}

/// The player's row by a client's log (none where its stages disagree).
fn row_in(log: &str) -> Option<usize> {
    let mut rows = log.lines().filter_map(|l| l.split_once("MG_LOOK ")?.1.trim().parse().ok());
    let first = rows.next()?;
    rows.all(|r: usize| r == first).then_some(first)
}

/// The pictures of the stations, with the items and with the hands empty,
/// and what was in the hands.
#[derive(Clone)]
struct Pictures {
    with: Vec<Vec<Rgba>>,
    bare: Vec<Vec<Rgba>>,
    hands: Hands,
    /// The player's row of appearance.2da.
    row: Option<usize>,
}

impl Pictures {
    /// A creature's item in each picture, against the first with the hands
    /// empty.
    fn masks(&self, c: &Cast, camera: &Camera, green: bool) -> Vec<Mask> {
        let bare = &self.bare[c.station][0];
        (self.with[c.station].iter())
            .map(|p| item_pixels(p, bare, around(c, camera), green))
            .collect()
    }
}

fn middle(m: &Mask) -> (i32, i32) {
    let n = m.len().max(1) as i32;
    (m.iter().map(|p| p.0).sum::<i32>() / n, m.iter().map(|p| p.1).sum::<i32>() / n)
}

/// How far a still item's pictures are moved from Moonglow's (the median
/// each way; none where there is nothing).
fn view(masks: &[Mask], ours: &[Mask]) -> Option<(i32, i32)> {
    let mut x = Vec::new();
    let mut y = Vec::new();
    for m in masks.iter().filter(|m| !m.is_empty()) {
        let (_, (dx, dy)) = (ours.iter().map(|o| shift(m, o)))
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .unwrap_or_default();
        x.push(dx);
        y.push(dy);
    }
    x.sort_unstable();
    y.sort_unstable();
    Some((*x.get(x.len() / 2)?, *y.get(y.len() / 2)?))
}

fn within(view: Option<(i32, i32)>) -> bool {
    view.is_some_and(|(x, y)| x.abs() <= SHIFT && y.abs() <= SHIFT)
}

/// Everything read of a set of pictures (the client's, or what stands in
/// for them) against Moonglow's, by what it changed ([`held_items`]:
/// today's `own` first), printed; the answers by tag, none of a station
/// whose cards are not where the camera asked has them
/// ([`not_the_camera`]).
fn read(
    what: &str,
    seen: &Pictures,
    ours: &[(&'static str, Pictures)],
    cameras: &[Camera],
    sky: &[i32],
) -> Vec<(&'static str, String)> {
    let off: Vec<Option<String>> =
        (0..STATIONS.len()).map(|s| not_the_camera(what, seen, cameras, s)).collect();
    let mut answers = read_without_cards(what, seen, ours, cameras, sky);
    for (tag, answer) in answers.iter_mut().filter(|a| !a.1.is_empty()) {
        if let Some(why) = &off[who(tag).station] {
            eprintln!("VOID ({what}) {tag}: {why} (without the cards: {answer})");
            *answer = NOT_ASKED.into();
        }
    }
    answers
}

/// [`read`] as it was before there were cards, for the controls whose
/// pictures are from another camera than the one asked or changed.
fn read_without_cards(
    what: &str,
    seen: &Pictures,
    ours: &[(&'static str, Pictures)],
    cameras: &[Camera],
    sky: &[i32],
) -> Vec<(&'static str, String)> {
    let by = |name: &str| &ours.iter().find(|o| o.0 == name).unwrap().1;
    let (own, rest) = (by("own"), by("rest"));
    // The still item of each station: the longswords, the rider's mace.
    let frame = |c: &Cast| {
        let camera = &cameras[c.station];
        let ours = own.masks(c, camera, false);
        let masks = seen.masks(c, camera, false);
        let like: Vec<f32> =
            masks.iter().map(|m| ours.iter().map(|o| best(m, o)).fold(0.0, f32::max)).collect();
        let pixels = masks.iter().map(Mask::len).min().unwrap_or(0);
        let like = median(like);
        eprintln!("{what}: {} (still): {pixels} pixels, like Moonglow's {like:.3}", c.tag);
        // (Where the view is: the item's shift in each picture, by the
        // phase of Moonglow's it fits best.)
        let view = view(&masks, &ours);
        eprintln!("VIEW ({what}) {}: {view:?}", c.tag);
        pixels >= LEAST / 2 && like >= 0.6 && within(view)
    };
    // (The goblin's station by its post.)
    let post = {
        let camera = &cameras[POST_AT.station];
        let ours = post_pixels(&own.with[POST_AT.station][0], camera);
        let like = median(
            (seen.with[POST_AT.station].iter())
                .map(|p| best(&post_pixels(p, camera), &ours))
                .collect(),
        );
        eprintln!("{what}: the post: {} pixels, like Moonglow's {like:.3}", ours.len());
        let masks: Vec<Mask> =
            seen.with[POST_AT.station].iter().map(|p| post_pixels(p, camera)).collect();
        let view = view(&masks, &[ours]);
        eprintln!("VIEW ({what}) post: {view:?}");
        like >= 0.6 && within(view)
    };
    let frames = [frame(who("h_sword")), frame(who("h_mount_off")), post, frame(who("h_sword3"))];
    let figures = |p: &Pictures, c: &Cast| -> Vec<Mask> {
        (p.with[c.station].iter())
            .map(|i| plain_difference(i, &p.bare[c.station][0], around(c, &cameras[c.station])))
            .collect()
    };
    let least = |m: &[Mask]| m.iter().map(Mask::len).min().unwrap_or(0);
    let most = |m: &[Mask]| m.iter().map(Mask::len).max().unwrap_or(0);
    let mut answers = Vec::new();
    for c in &CAST {
        let camera = &cameras[c.station];
        let moved = figures(seen, c);
        eprintln!(
            "{what}: {}: {} to {} pixels differ plainly from the emptied picture's",
            c.tag,
            least(&moved),
            most(&moved)
        );
        let answer = match c.ask {
            Ask::Flail => {
                let ours =
                    Ours { own: own.masks(c, camera, false), rest: rest.masks(c, camera, false) };
                let all = seen.masks(c, camera, false);
                let kept = still_enough(seen, own, c, camera);
                let masks: Vec<Mask> = kept.iter().map(|&i| all[i].clone()).collect();
                let n = numbers(&masks, &ours);
                let floor = numbers(&ours.own, &ours).steady.min(numbers(&ours.rest, &ours).steady);
                let v = verdict(&n, frames[c.station] && kept.len() >= 4, floor);
                eprintln!(
                    "{what}: {}: {} item pixels ({:?}), {} telling; like its own pose {:.3}, rest \
                     {:.3} (the two {:.3}); its pictures like each other {:.3} (Moonglow's {floor:.3}): {v}",
                    c.tag,
                    n.pixels,
                    masks.iter().map(Mask::len).collect::<Vec<_>>(),
                    n.telling,
                    n.own,
                    n.rest,
                    n.apart,
                    n.steady
                );
                // (A swing is like Moonglow's swung pictures, or it is
                // something else.)
                let swung = by("swung").masks(c, camera, false);
                let like = |m: &Mask| swung.iter().map(|o| best(m, o)).fold(0.0, f32::max);
                let swing = median(masks.iter().map(like).collect());
                let w = if v == "a swing" && swing < 0.6 { "something else" } else { v };
                eprintln!("SWING ({what}) {}: like the swung {swing:.3}: {v} -> {w}", c.tag);
                (if w == "at rest" { AT_REST } else { w }).to_string()
            }
            Ask::Shield => {
                let green = seen.masks(c, camera, true);
                let place = green.first().map(middle);
                // (Nothing is said unless the station's own still item is
                // where Moonglow has it, and the log has the right things
                // in this one's hands at the one stage and nothing at the
                // other; and not drawn only where he is seen in the same
                // pictures, by his body against the sky and, the rider, by
                // his own mace.)
                let foot = who("h_foot");
                let hands = |bare| seen.hands.get(&(c.station, bare, c.tag.to_string())).cloned();
                let right = hands(false) == Some(hands_of(c.who))
                    && hands(true) == Some(hands_of(Who::Man(None)));
                let box_ = around(c, camera);
                let body = |p: &Pictures| -> Vec<Mask> {
                    p.with[c.station].iter().map(|i| body_pixels(i, box_, sky[c.station])).collect()
                };
                let (theirs, mine) = (body(seen), body(own));
                let like: Vec<f32> = (theirs.iter())
                    .map(|m| mine.iter().map(|o| best(m, o)).fold(0.0, f32::max))
                    .collect();
                // (The least: he must be in every picture.)
                let like = like.into_iter().fold(1.0f32, f32::min);
                let rider = matches!(c.who, Who::Mounted(_));
                let there = least(&theirs) >= LEAST && like >= 0.6 && (!rider || frame(c));
                eprintln!(
                    "BODY ({what}) {}: {} pixels against the sky (Moonglow's {}), like {like:.3}; \
                     hands {right}; there {there}",
                    c.tag,
                    least(&theirs),
                    least(&mine)
                );
                let proven = there && least(&seen.masks(foot, &cameras[1], true)) >= SHIELD;
                let v = if !frames[c.station] || !right {
                    "can't tell".into()
                } else if least(&green) >= SHIELD {
                    let mut like: Vec<(f32, &str)> = (ours.iter())
                        .map(|(name, p)| {
                            let masks = p.masks(c, camera, true);
                            let l = green
                                .iter()
                                .map(|g| masks.iter().map(|m| best(g, m)).fold(0.0, f32::max));
                            (median(l.collect()), *name)
                        })
                        .collect();
                    like.sort_by(|a, b| b.0.total_cmp(&a.0));
                    eprintln!("{what}: {}: the shield like {like:?}", c.tag);
                    match like[0] {
                        (l, name) if l >= 0.6 => format!("drawn as {name}"),
                        _ => {
                            let stage = STAGES.iter().position(|s| *s == (c.station, false));
                            eprintln!(
                                "{what}: {}: UNNAMED PLACE: look at client_s{}_0.png first",
                                c.tag,
                                stage.unwrap() + 1
                            );
                            "drawn elsewhere".into()
                        }
                    }
                } else if most(&green) <= NO_SHIELD && proven {
                    "not drawn".into()
                } else {
                    "can't tell".into()
                };
                eprintln!(
                    "{what}: {}: green {} to {} around {place:?}: {v}",
                    c.tag,
                    least(&green),
                    most(&green)
                );
                v.strip_prefix("drawn as ").map_or(v.clone(), drawn_as)
            }
            Ask::Still => String::new(),
            Ask::Nothing => {
                let green = most(&seen.masks(c, camera, true));
                let metal = most(&seen.masks(c, camera, false));
                eprintln!("{what}: {}: green {green}, metal {metal}", c.tag);
                if green <= NO_SHIELD { "nothing".into() } else { format!("{green} green") }
            }
            Ask::Figure => {
                let h = [seen, own, rest].map(|p| heights(p, c, cameras));
                eprintln!("{what}: {}: feet, top, pixels: {h:?} (seen, chain, own scale)", c.tag);
                match h {
                    [Some(s), Some(chain), Some(one)] if s.2 >= FIGURE && frames[2] => {
                        // (Feet and top both within a quarter of the two
                        // rules' difference.)
                        let near = |to: (f32, f32, usize)| {
                            (s.0 - to.0).abs() <= (one.0 - chain.0).abs() / 4.0
                                && (s.1 - to.1).abs() <= (one.1 - chain.1).abs() / 4.0
                        };
                        match (near(chain), near(one)) {
                            (true, false) => "the chain's scale".into(),
                            (false, true) => "its own scale".into(),
                            (false, false) => "something else".into(),
                            _ => "can't tell".into(),
                        }
                    }
                    _ => "can't tell".into(),
                }
            }
            Ask::Tail => {
                let twin = least(&figures(seen, who("h_bodak_off")));
                let ratio = least(&moved) as f32 / twin.max(1) as f32;
                for (name, p) in ours {
                    let masks = figures(p, c);
                    let l = median(
                        (moved.iter())
                            .map(|g| masks.iter().map(|m| best(g, m)).fold(0.0, f32::max))
                            .collect(),
                    );
                    eprintln!(
                        "{what}: {}: like {name}'s {l:.3} ({} pixels, {:?})",
                        c.tag,
                        least(&masks),
                        middle(&masks[0])
                    );
                }
                eprintln!("{what}: {}: {ratio:.2} times its twin's {twin} pixels", c.tag);
                // (Is it the creature its twin is? By the two figures' mean
                // colors in one picture; and how far a figure's own differ
                // from picture to picture.)
                let off = who("h_bodak_off");
                let per = [c, off].map(|f| -> Vec<[f32; 3]> {
                    (seen.with[f.station].iter().zip(figures(seen, f)))
                        .map(|(p, m)| mean_color(p, &m))
                        .collect()
                });
                let far = |a: [f32; 3], b: [f32; 3]| {
                    a.iter().zip(b).map(|(a, b)| (a - b).abs()).fold(0.0, f32::max)
                };
                let colors = [per[0][0], per[1][0]];
                let apart: f32 = far(colors[0], colors[1]);
                let spread = (per.iter())
                    .flat_map(|p| p.iter().flat_map(|a| p.iter().map(|b| far(*a, *b))))
                    .fold(0.0, f32::max);
                eprintln!(
                    "COLORS ({what}) {}: {colors:.0?}, {apart:.1} apart; from picture to picture \
                     {spread:.1}",
                    c.tag
                );
                // The tail's own pixels, where it hangs at the hip and at the
                // root: those of Moonglow's figure with it and not without.
                let body = &figures(own, c)[0];
                let mut at: Vec<(f32, &str)> = [("the hip", rest), ("the root", by("swung"))]
                    .map(|(name, p)| {
                        let with = &figures(p, c)[0];
                        let tail: Mask = with.difference(body).copied().collect();
                        let share = median(
                            (moved.iter())
                                .map(|m| tail.intersection(m).count() as f32 / tail.len() as f32)
                                .collect(),
                        );
                        eprintln!(
                            "{what}: {}: at {name} the tail has {} pixels around {:?}: {share:.3} of \
                             them differ",
                            c.tag,
                            tail.len(),
                            middle(&tail)
                        );
                        (share, name)
                    })
                    .to_vec();
                at.sort_by(|a, b| b.0.total_cmp(&a.0));
                if twin < FIGURE || !frames[3] || spread > SAME {
                    "can't tell".into()
                } else if apart >= OTHER && ratio >= 0.8 {
                    "something else".into()
                } else if apart > SAME {
                    "can't tell".into()
                } else if ratio >= 1.5 {
                    match (at[0], at[1]) {
                        ((a, name), (b, _)) if a >= 0.5 && a - b >= 0.2 => {
                            format!("drawn at {name}")
                        }
                        _ => "drawn elsewhere".into(),
                    }
                } else if (0.8..=1.2).contains(&ratio) && at[0].0 <= 0.1 {
                    "not drawn".into()
                } else {
                    "can't tell".into()
                }
            }
            Ask::Twin => String::new(),
        };
        answers.push((c.tag, answer));
    }
    answers
}
/// The pixels below which a whole figure says nothing.
const FIGURE: usize = 1500;
/// How far apart (of 255, the channel's that is farthest) the mean colors of
/// a figure and its twin are when they are one creature, at most, and when
/// they are two, at least.
const SAME: f32 = 15.0;
const OTHER: f32 = 25.0;

const TITLE: &str = "Neverwinter Nights: Enhanced Edition";

/// What else runs, where the runner's own test puts a stand-in
/// (`MG_HELD_STUB`: a program that takes `windows`, `shot PATH` or
/// run-client.sh's arguments, its client's name in `MG_HELD_STUB_CLIENT`)
/// and where it does not.
struct Others {
    stub: Option<std::ffi::OsString>,
    /// This run's own client's argument.
    own: String,
}

impl Others {
    fn of(dir: &Path) -> Others {
        let own = format!("-userdirectory {}/user", dir.display());
        Others { stub: std::env::var_os("MG_HELD_STUB"), own }
    }

    fn name(&self) -> String {
        let real = || "nwmain-linux".to_string();
        match self.stub {
            Some(_) => std::env::var("MG_HELD_STUB_CLIENT").unwrap_or_else(|_| real()),
            None => real(),
        }
    }

    fn tool(&self) -> std::process::Command {
        match &self.stub {
            Some(stub) => std::process::Command::new(stub),
            None => {
                let mut c = std::process::Command::new("python3");
                c.arg(common::repo().join("tools/aurora/xdrive.py"));
                c
            }
        }
    }

    fn ps(&self) -> String {
        let out = std::process::Command::new("ps")
            .args(["-ww", "-o", "pid,lstart,args", "-C", &self.name()])
            .output();
        String::from_utf8_lossy(&out.unwrap().stdout).into_owned()
    }

    /// A client that is not this run's own.
    fn client(&self) -> Result<(), String> {
        let ps = self.ps();
        let mine = |l: &str| l.split_once(&self.own).is_some_and(|(_, r)| !r.starts_with('/'));
        match ps.lines().skip(1).find(|l| !mine(l)) {
            Some(l) => Err(format!("another client: {l}")),
            None => Ok(()),
        }
    }

    /// The client's windows, by their title.
    fn windows(&self) -> Result<usize, String> {
        // (A window gone as they are listed fails the listing.)
        for _ in 0..3 {
            let out = self.tool().arg("windows").output().map_err(|e| e.to_string())?;
            if out.status.success() {
                let text = String::from_utf8_lossy(&out.stdout);
                return Ok(text.lines().filter(|l| l.contains(TITLE)).count());
            }
        }
        Err("the windows can't be listed".into())
    }

    /// Nobody else's client and `n` windows of the title, or why not.
    fn alone(&self, n: &[usize], when: &str) -> Result<(), String> {
        self.client().map_err(|e| format!("{e} ({when})"))?;
        match self.windows().map_err(|e| format!("{e} ({when})"))? {
            w if n.contains(&w) => Ok(()),
            w => Err(format!("{w} windows of the title ({when})")),
        }
    }
}

/// Every file under `dir`, by its path from there, with its bytes (none of
/// what is neither file nor folder).
fn files_under(dir: &Path) -> std::collections::BTreeMap<PathBuf, Option<Vec<u8>>> {
    let mut out = std::collections::BTreeMap::new();
    let mut open = vec![dir.to_path_buf()];
    while let Some(folder) = open.pop() {
        for entry in std::fs::read_dir(&folder).unwrap_or_else(|e| panic!("{folder:?}: {e}")) {
            let (path, kind) = entry.and_then(|e| Ok((e.path(), e.file_type()?))).unwrap();
            if kind.is_dir() {
                open.push(path);
                continue;
            }
            let bytes = kind.is_file().then(|| std::fs::read(&path).unwrap());
            out.insert(path.strip_prefix(dir).unwrap().to_path_buf(), bytes);
        }
    }
    out
}

/// Whether the client may be started: the files it reads of the scratch
/// folder are those frozen before (`MG_HELD_FROZEN`, a folder with their
/// `user`), the same and no other, byte for byte, and the runner has written
/// no void (`MG_HELD_VOID`, a file that isn't there).
fn as_frozen(dir: &Path) -> Result<(), String> {
    let set = |name| std::env::var_os(name).map(PathBuf::from).ok_or(format!("no {name}"));
    let (frozen, void) = (set("MG_HELD_FROZEN")?.join("user"), set("MG_HELD_VOID")?);
    if !frozen.is_dir() {
        return Err(format!("no frozen scratch at {}", frozen.display()));
    }
    let (made, frozen) = (files_under(&dir.join("user")), files_under(&frozen));
    for path in frozen.keys().chain(made.keys()) {
        let same =
            matches!((made.get(path), frozen.get(path)), (Some(Some(a)), Some(Some(b))) if a == b);
        if !same {
            return Err(format!("THE SCRATCH IS NOT THE FROZEN FILES ({})", path.display()));
        }
    }
    eprintln!("MG_RUN the scratch is the {} frozen files", frozen.len());
    match void.try_exists() {
        Ok(false) => Ok(()),
        Ok(true) => Err("THE RUNNER HAS CALLED THE RUN VOID".into()),
        Err(e) => Err(format!("{}: {e}", void.display())),
    }
}

/// Runs the client once and takes eight pictures of each of [`STAGES`], kept as
/// `client_s<stage>_<i>.png`, each with its time in `client_times.txt`.
/// Another client, or a window of the title too many or too few, before the
/// start: not run; as it loads, at a stage's start, before or after any
/// picture: the run is void (`VOID.txt` says why, the picture is kept as
/// `client_void.png`, and nothing is read of any). Between two looks nothing
/// is seen: a window that comes and goes within a picture's taking is not.
/// A picture later than a second before the next stage's jump is void too.
/// Gaps of 0.37 s or what a picture and its looks take: with the
/// items' loops of 0.5 s, 1 s (the swung one's) and the idle's of 2 s, eight pictures fall
/// at phases apart; the times are measured.
fn run_client(dir: &Path) -> Option<Pictures> {
    use std::process::Stdio;
    let others = Others::of(dir);
    let _only = others.stub.is_none().then(common::client_lock);
    // (The runner's own test holds the start up.)
    if others.stub.is_some()
        && let Ok(wait) = std::env::var("MG_HELD_STUB_WAIT")
    {
        std::thread::sleep(Duration::from_secs(wait.parse().unwrap()));
    }
    let ps = || others.ps();
    let before = ps();
    eprintln!("MG_RUN ps before:\n{before}");
    assert!(
        before.lines().nth(1).is_none(),
        "a client runs already: not started (the display lock is held)"
    );
    if let Err(why) = others.alone(&[0], "before the start") {
        panic!("{why}: not started");
    }
    if let Err(why) = as_frozen(dir) {
        panic!("{why}: nothing started");
    }
    let log = dir.join("user/logs/nwclientLog1.txt");
    let display = std::env::var("DISPLAY").unwrap_or_default();
    // (The runner's own test puts a harmless stand-in for the launcher.)
    let mut launcher = match &others.stub {
        Some(stub) => std::process::Command::new(stub),
        None => common::client_script(),
    };
    let mut child = launcher
        .arg(dir)
        .args(["+TestNewModule", "MgScene"])
        .stdout(Stdio::null())
        .stderr(Stdio::inherit())
        .spawn()
        .ok()?;
    eprintln!("MG_RUN run-client.sh PID {} on DISPLAY {display}, {}", child.id(), dir.display());
    let start = std::time::Instant::now();
    let mut times = String::new();
    let mut out = vec![Vec::new(); STAGES.len()];
    let mut void = None;
    'stages: for (k, shots) in out.iter_mut().enumerate() {
        let mark = format!("MG_STAGE {}", k + 1);
        loop {
            if std::fs::read_to_string(&log).is_ok_and(|l| l.contains(&mark)) {
                break;
            }
            void = others.client().err().map(|e| format!("{e} (before stage {})", k + 1));
            if void.is_some() {
                break 'stages;
            }
            let ended = child.try_wait().is_ok_and(|s| s.is_some());
            if ended || start.elapsed() > Duration::from_secs(600) {
                eprintln!("MG_RUN {mark} did not come (ended {ended})");
                break 'stages;
            }
            std::thread::sleep(Duration::from_millis(200));
        }
        let marked = std::time::Instant::now();
        if k == 0 {
            eprintln!("MG_RUN ps at the first stage:\n{}", ps());
            void = others.alone(&[1], "once it has loaded").err();
            if void.is_some() {
                break 'stages;
            }
        }
        // (The window's picture lags: see the test's comment.)
        std::thread::sleep(Duration::from_secs(LAG));
        for i in 0..STAND_IN.len() {
            let began = std::time::Instant::now();
            let shot = dir.join(format!("client_s{}_{i}.png", k + 1));
            let when = format!("picture {i} of stage {}", k + 1);
            // (A picture's look after it is the next one's before it.)
            if i == 0 {
                void = others.alone(&[1], &format!("before {when}")).err();
            }
            if void.is_some() {
                break 'stages;
            }
            let mut tool = others.tool();
            match others.stub {
                Some(_) => tool.arg("shot"),
                None => tool.args(["winshot", TITLE]),
            };
            let ok = tool.arg(&shot).status().is_ok_and(|s| s.success());
            let took = began.elapsed();
            void = others.alone(&[1], &format!("after {when}")).err();
            if void.is_none() && marked.elapsed().as_secs_f32() > EVERY - SETTLE - 1.0 {
                void = Some(format!("{when} too late for its stage"));
            }
            if void.is_some() {
                let _ = std::fs::rename(&shot, dir.join("client_void.png"));
                break 'stages;
            }
            if !ok {
                eprintln!("MG_RUN no picture {i} of stage {}", k + 1);
                break 'stages;
            }
            let at = began.duration_since(start) + took / 2;
            times += &format!(
                "s{} {i} at {:.3} s, took {:.3} s\n",
                k + 1,
                at.as_secs_f64(),
                took.as_secs_f64()
            );
            shots.push(common::read_png(&shot));
            std::thread::sleep(Duration::from_millis(370).saturating_sub(began.elapsed()));
        }
    }
    common::stop_client(&mut child);
    if let Some(why) = &void {
        eprintln!("MG_RUN VOID: {why}");
        std::fs::write(dir.join("VOID.txt"), why).unwrap();
    }
    eprintln!("MG_RUN run-client.sh ended {:?}; ps after:\n{}", child.try_wait(), ps());
    std::fs::write(dir.join("client_times.txt"), &times).unwrap();
    eprintln!("{times}");
    if void.is_some() || out[..NEEDED].iter().any(|s| s.len() != STAND_IN.len()) {
        return None;
    }
    Some(arranged(&out, &std::fs::read_to_string(&log).unwrap_or_default()))
}

/// The stages' pictures by station.
fn arranged(out: &[Vec<Rgba>], log: &str) -> Pictures {
    let take = |station: usize, bare: bool| {
        out[STAGES.iter().position(|s| *s == (station, bare)).unwrap()].clone()
    };
    Pictures {
        with: (0..STATIONS.len()).map(|s| take(s, false)).collect(),
        bare: (0..STATIONS.len() - 1).map(|s| take(s, true)).collect(),
        hands: hands_in(log),
        row: row_in(log),
    }
}

/// A run's pictures, read again from its folder.
fn kept(dir: &Path) -> Pictures {
    assert!(!dir.join("VOID.txt").exists(), "a void run: {}", dir.display());
    let all: Vec<Vec<Rgba>> = (1..=STAGES.len())
        .map(|k| {
            (0..STAND_IN.len())
                .map(|i| dir.join(format!("client_s{k}_{i}.png")))
                .filter(|p| k <= NEEDED || p.exists())
                .map(|p| common::read_png(&p))
                .collect()
        })
        .collect();
    let log = std::fs::read_to_string(dir.join("user/logs/nwclientLog1.txt")).unwrap_or_default();
    arranged(&all, &log)
}

/// What the client draws of sixteen creatures, against Moonglow's pictures of
/// the same scene from the same camera as it draws them today (`own`) and
/// otherwise (`rest`, `swung`, `ground`, `horse`: scratch models in
/// Moonglow's own user folders, the client's has none of them). A station at
/// a time ([`STAGES`]), first as they are, then emptied: what they hold
/// destroyed, or, where the creature itself is read, the creature.
///
/// A run takes the window's picture 7 s after a stage's mark, eight times,
/// and the next stage's jump comes 18 s after the mark: the window may lag up
/// to 7 s, plus the 8 s from the jump to the mark, and a picture may take up
/// to 1.3 s; each one's time is logged. `MG_HELD_REPLAY=<folder>` reads a
/// run's pictures again, with no client.
///
/// Not as shipped: scripts off and the commoners' faction, so that none
/// fights (a fighting stance has animations of the flails' own); the metal,
/// the shield's face and the post painted; the goblin, the tanarukk and the
/// bodaks hold nothing.
///
/// The rules, written before the run (pictures: eight of each stage; "like":
/// the pixels both have, of those either has, at the best of the idle's eight
/// phases and up to 8 pixels each way; medians). An item's pixels are those
/// painted with it and not with it destroyed, same creature and place (a
/// body's motion paints nothing); a figure's are those that differ by more
/// than 24 from the picture without it.
///
/// A flail: its own pose, 0.6 or more like Moonglow's own pose, and over rest
/// by half of what tells Moonglow's two apart; at rest, the same the other
/// way around; a swing (another of its animations: it has no dangly mesh),
/// under 0.6 like both, any two pictures less alike, by 0.1, than any two of
/// Moonglow's, and 0.6 or more like Moonglow's swung pictures (ruled before
/// any client picture: without it a man's flail in the stinger's place read
/// as a swing, 0.075 like them, D:1805, where the real ones are 0.806, D:256,
/// 0.856, D:260, 0.832, D:264, and 0.873, D:293; a swing by another animation
/// than `1hreadyr` is then something else); something else, under 0.6 like
/// both and steady or like no swung one. That 0.6 does not tell an own pose
/// from a swing: own pictures are 0.499 to 0.622 like the swung ones (D:111,
/// D:103, D:139, D:107). Steadiness does: the least alike two pictures of an
/// own pose are 0.610 to 0.825 (D:102, D:106, D:110, D:138), a swing's 0.207
/// to 0.281 (D:255, D:259, D:263, D:292), and a swing must be under
/// Moonglow's 0.417, 0.410, 0.393, 0.701 (same lines) less 0.1: by 0.089,
/// 0.103, 0.020 and 0.320 (computed), the morningstar's 0.020 being little
/// (0.029 at the old camera; the same 0.020 by Moonglow's own shaders), and
/// one set of pictures says nothing of how it varies. Such a miss reads as
/// something else; can't tell, under 120 pixels in a picture, under 80 that
/// only one pose has, the station's longsword under 60 pixels or 0.6 like
/// Moonglow's, or none of these. A swing too small to leave 0.6 reads as the
/// pose it is about: the log's "like each other" beside Moonglow's. Pictures
/// in which the body moved past Moonglow's idle (a fidget: [`still_enough`])
/// are left out, and under four left is can't tell; a fidget that moves the
/// body little and the hand much still could read as a swing, so a swing is
/// looked at before it is believed. "At rest" is said of the item in its
/// place and not of whose hand holds it, which is not measured (ruled before
/// any client picture: a dwarf's flails at rest read as at rest, 0.875,
/// D:1767, 0.893, D:1771, 0.888, D:1775, which is true of them); the same for
/// the shield and whose arm (a dwarf's, 0.960, D:1780).
///
/// The camera asked: every picture of a station, with everything and emptied,
/// has four of its six cards or more, and every card seen within two pixels
/// of its place ([`not_the_camera`]; a card seen has half to one and a half
/// of its pixels within 24 of its place), or every answer of that station is
/// can't tell, "not the camera asked". The two pixels and the four were ruled
/// before any drawing; 24, the half and the half again and the 40 of cyan
/// were written before any was drawn, no reason given. Moonglow's own are
/// 0.42 off at most (D:382 to D:386), one 0.02 m, 0.05 degrees and 0.005 m
/// off 1.64 (D:1313 to D:1317); the fitted one of 48 degrees, one 0.25 m up
/// and one turned 3 degrees are refused at every station. That the client
/// follows the order where it is given here is not shown: it was read a
/// second after entry (`docs/findings.md`), and here it is given 2 s after a
/// jump, the camera's locks let go half a second before and put back a second
/// after; the cards say whether it was.
///
/// A station's view: how far its still item (the longswords, the other
/// rider's mace; the post) is moved from where Moonglow has it, looked for up
/// to 24 pixels each way, the median of the pictures'; over 8 either way,
/// every answer of that station is can't tell, and so it is where that item
/// is under 60 pixels or 0.6 like. (The true cases' are 0 to 3 aside and 3 to
/// 6 down, D:93, D:95, D:97, D:99: 6 was seen before 8 was made a rule; 8 is
/// the likeness's own reach, from before any of them. The controls: 9 aside,
/// 9 down, can't tell for all; 8 aside, every answer as without.)
///
/// A shield: can't tell unless its station's view is right and the log has
/// its own two things in this one's hands at the stage and nothing in them at
/// the emptied one (`MG_HOLDS`). Drawn, 150 green pixels or more in every
/// picture, where by the picture of Moonglow's it is 0.6 or more like (`rest`
/// the forearm, `swung` the hand, `ground` the origin, `horse` the horse's
/// foreleg bone), else elsewhere; not drawn, 10 or fewer in every picture,
/// the man's on foot 150 or more, and he himself in every one of the same
/// pictures: his body against the empty sky (120 pixels or more, 0.6 or more
/// like Moonglow's) and, the rider, his own mace (60 pixels, 0.6 like, in its
/// place within 8); else can't tell. The creatures without one: 10 green
/// pixels at most. `own` of the man and of the man on foot is "as Moonglow
/// draws it" and no more: their five pictures of Moonglow's are one (D:115,
/// D:128), and the first of five equals is named. The man on foot is never
/// "not drawn": his own green is what proves the color. A body is what is
/// unlike the sky (its corner's color) by over 40 and unpainted, above the
/// row 12 over where the empty picture's ground begins (row 359, D:87 to
/// D:90). The true rider's is 0.799 (D:122), 0.774 and 0.765 with the shield
/// in front (D:198, D:275), one a meter aside 0.192 (D:2101), none 0
/// (D:2042); the man's 0.921 (D:114), none 0 (D:2154).
///
/// A goblin, a tanarukk: feet and top above the post's foot, by the post's
/// 1.5 m in the same picture; a rule's where both are within a quarter of the
/// two rules' difference of its own; neither, something else; under 1500
/// pixels, or the post under 0.6 like Moonglow's or over 8 pixels off (the
/// camera looks elsewhere), can't tell. Who it is is not asked: a creature of
/// the right height by chance reads as a rule.
///
/// A bodak's tail, in this order. Can't tell: the twin under 1500 pixels, the
/// station's longsword not where Moonglow's is, or a figure's own mean colors
/// in any two pictures over 15 apart. By how far apart its mean color and its
/// twin's are in one picture: something else, 25 or more, at 0.8 times the
/// twin's pixels or over; can't tell, over 15 otherwise. The color right:
/// drawn, 1.5 times its twin's pixels or more, at the hip or the root by
/// which of Moonglow's tails has 0.5 of its pixels there and 0.2 over the
/// other, else elsewhere; not drawn, 0.8 to 1.2 times and 0.1 or less of
/// either tail; else can't tell. The colors: a man and a tanarukk in its
/// place read as not drawn without them, 164 and 28.0 apart (D:1742, D:1813);
/// the true cases are 0.4, 7.6 and 10.7 (D:147, D:224, D:301, the last two
/// with the tail's own color in them), so 15 is 4.3 over the farthest. 25 was
/// set just under what was seen at the old camera, 2.6 under the tanarukk's
/// 27.6, where a figure's own spread was 1.3, two spreads; it is 3.0 under
/// now, the spread 1.2 (D:1813). The client's light on either, its tone or
/// another pose could move that under 25, and then it is can't tell, not an
/// answer, as long as it is over 15; a creature under 15 from a bodak is not
/// told apart. The controls: a figure changing from picture to picture, can't
/// tell with its tail not drawn and drawn at the hip alike; a bigger creature
/// (an ogre, 3.97 times, D:3065, 141.0 apart, D:3066), something else by its
/// color, "elsewhere" without it. 0.5 and 0.2 were 0.8 and 0.1 until a dry
/// run failed both true cases (the hip's share 0.616; V:251, V:252, V:169):
/// chosen to pass Moonglow's own true cases. They are now 0.708 and 0.803,
/// the other place's 0.079 and 0.094 (D:225, D:303, D:226, D:302). Between
/// 0.2 and 0.5 lies no wrong case of a real figure: the nearest is the
/// ogre's, 0.166 at the root and 0.084 at the hip (D:3068, D:3067), then the
/// tanarukk's 0.048 (D:1815) and the man's 0.008 (D:1744), so that nothing
/// seen says where in 0.2 to 0.7 the limit belongs.
///
/// The see-through placeables: not read here but by a script over the kept
/// pictures (stage 9's) and Moonglow's of station 4, drawn by this code and
/// by b78c80d6's parent (this test, run there); the rules: the parent's and
/// today's pictures are laid on the client's by the pixels they share (scale
/// within 3%, 10 pixels each way), and at the pixels where they differ by
/// over 24 the client's are nearer today's or the parent's: the difference of
/// the two mean distances, of the mean distance between the two. Median of
/// the eight pictures 0.25 or more: today's order; -0.25 or less: the
/// parent's; between, under 40 such pixels in a picture, or the shared pixels
/// off by more than 20 a channel (the median): can't tell. (Tried: scale 0.97
/// to 1.03 and each way -8 to 8 in steps of 2, then finer about the best,
/// 0.00875 and 1.75 past those at most. The pixels are those in a band 9
/// about the differences: those left after the laying are fewer than N's
/// counts.) A wrong creature scored 0.29 and was stopped by 25.5 over 20
/// alone (C:12).
///
/// Every limit is chosen, not read. When each was set: before Moonglow's
/// numbers, or with no record of which came first: 0.6, 0.1, 120 and its
/// half, 60, 80, 150, 10, 24, 8, 1500, 1.5, 0.8, 1.2, the quarter, three
/// pixels a row, the paint's 40; no reason is given for any but 8 (what the
/// camera's fit and the sway leave). After numbers of Moonglow's own were
/// seen: 0.5 and 0.2 of a tail (above; to pass its own true cases); the
/// fidget's third and 100 pixels, the four pictures left and the post's 0.6
/// (after dry runs 6 and 7; a fidget must go and a black view must not
/// answer, no reason for the figures); 0.6 like the swung pictures, 15 and 25
/// (after dry runs 13 to 15, reasons above); the placeables' 0.25, 40, 20,
/// the 3%, the 10 pixels (9.75), the 24 and 8 of what differs and the band 9
/// (no record that any was first; no reason). After the reader's check,
/// before their own numbers: a body's 120, 0.6 and 40, the row 12 (8 and 4
/// more: the reach and a margin, no reason for 4), a view's 8, the hands'
/// exact match. 24 pixels of search is three times 8, chosen only to see past
/// it. The 7 s before a stage's pictures are for the window's lag and are
/// chosen, as are 26 and 8 s of a stage, which follow from it: the one figure
/// kept is one to four seconds without the steady frames this run has
/// (`client_nui.rs`, `FRAMES`); with them the pictures still run seconds
/// behind, and further over a long run (the note "Client readings: picture
/// lag"), no figure given. What a longer lag costs is no more than can't
/// tell: a stage's neighbors are other stations, whose cards stand elsewhere
/// ([`lagged`], every stage and neighbor, one picture and all of them); and
/// four stages late, where the cards are the same ones, nothing is found. Not
/// shown: a picture of the right station while the client still fades out
/// what was destroyed (a lag over 12 s).
///
/// `KNOWN` is what is left of the controls that read as an answer, the post
/// 0.2 m nearer: it moves a height by 0.046 m at most (computed: the goblin's
/// feet -0.0086 + 0.0533 = 0.0447, D:1993, D:133; the tanarukk's -0.0259 +
/// 0.0710 = 0.0451, D:1995, D:135), inside every limit of height (0.10 to
/// 0.13, below).
///
/// Where a figure is from (the run's logs, by name): D is `dry-cam3.log`, the
/// game's shaders, the camera asked, commit 31421834 (`dry-own1.log`,
/// Moonglow's own shaders, has the same answers, and the same margins under
/// 0.05). Before the camera's change the figures were `dry18a.log`'s, the
/// same run INFERRED (`dry18.log`, as this said, is not kept; every line
/// cited agreed): no answer and no control's changed, every bound is as it
/// was. R `ref5.log` (the game's files), X `ref6.log` (the same, one length),
/// N `cand_noise.log`, S `cand_self3.log`, C `cand_controls.log`, the last
/// three by `cand_noise.py` and `cand_read3.py`, V `dry3.log`.
///
/// Predicted: every flail its own pose, steady: like its own and like rest,
/// flailh 0.867, 0.215 (D:102), flaill 0.909, 0.196 (D:106), mstar 0.915,
/// 0.233 (D:110), stinger 0.963, 0.257 (D:138); at rest they would be 0.220,
/// 0.891 (D:178), 0.196, 0.886 (D:182), 0.232, 0.890 (D:186), 0.262, 0.940
/// (D:215); a swing 0.377, 0.208 (D:255), 0.444, 0.182 (D:259), 0.384, 0.222
/// (D:263), 0.408, 0.252 (D:292). The light flail and the morningstar inherit
/// the heavy one's head (R:124, R:125), which has no `pause1` (R:22 to R:88)
/// and a `default` of 0.5 s (R:75), its keys two and equal (R:89 on).
///
/// The man's shield on foot drawn: 2688 to 2705 green, 0.957 like (D:128,
/// D:129). The rider's shield, by each place it may be drawn (green pixels,
/// their middle in the picture): not drawn: 0 (D:82) - predicted, `pmh3` has
/// no `lforearm` (R:8); on the forearm (`rest`): 404 to 417 around 194, 271
/// (D:83); in the hand (`swung`): 1272 to 1307 around 188, 272 (D:84); on the
/// ground at the rider's origin (`ground`): 1383 around 248, 437 (D:85); on
/// the horse's foreleg bone (`horse`): 2769 to 2783 around 194, 407 (D:86);
/// elsewhere: 150 or more green, none of these 0.6 like. No name is put on
/// that place from the numbers: the run's log says UNNAMED PLACE and which
/// picture to look at.
///
/// The goblin and the tanarukk at the chain's scale: 0.58, computed as 1 x
/// 0.58 x 1 (R:16, R:17, R:21), and 0.6798, computed as 1 x 0.66 x 1.03 x 1
/// (R:18 to R:21). Feet and top, meters: goblin, chain -0.05 and 1.17, its
/// own scale 0.44 and 1.67 (D:133); tanarukk, chain -0.08 and 1.40, its own
/// scale 0.31 and 1.79 (D:135). How near is near, computed, a quarter of the
/// difference: goblin (0.445 + 0.052) / 4 = 0.12 feet, (1.674 - 1.169) / 4 =
/// 0.13 top; tanarukk (0.305 + 0.078) / 4 = 0.10 feet, (1.788 - 1.404) / 4 =
/// 0.10 top. Moonglow Viewer's report (not a file read here) of 124 shifted
/// blueprints that match the chain rule within 0.0001 m, and 890 and 567
/// predicted not to shift that do not, shows that our code follows that rule
/// and nothing about the game: the client's picture alone decides.
///
/// The bodak's tail not drawn (no `tail` node, R:15): 0.93 times its twin's
/// pixels (D:146), no more than 0.002 of either tail's (D:148, D:149); at the
/// hip it would be 3.64 times (D:223), at the root 4.02 (D:300).
///
/// The see-through placeables: NOT PREDICTED at this camera until the rival's
/// pictures (b78c80d6's parent's) are drawn at it; what follows (N, S, C) is
/// the old camera's. `plc_x0_vfl`, static and dynamic, today's order. (Parent
/// and today differ in 341 and 294 pixels by over 24, two draws of one code
/// in 0: N:1 to N:6.) `plc_j08` dynamic: today's order too, as the rule gives
/// it: today's own pictures from a camera a little off print today's order,
/// median +0.83 at 56 such pixels (S:8; 95 in the whole object, N:4), the
/// parent's print the parent's order, -0.28 (S:11), 0.03 over the limit, so
/// that a client that draws it the parent's way may as well read can't tell.
#[test]
#[ignore]
fn held_items() {
    let _ = oracle_tool!("nwn_script_comp");
    let run = std::env::var_os("MG_HELD_CLIENT").is_some();
    // (The runner's own test takes neither the display nor the GPU.)
    let stub = std::env::var_os("MG_HELD_STUB").is_some();
    assert!(run || !stub);
    if run && !stub {
        crate::common::gpu_after_display();
    } else if !stub {
        mg_testkit::gpu::hold();
    }
    let replay = std::env::var_os("MG_HELD_REPLAY").map(PathBuf::from);
    assert!(!run || replay.is_none());
    assert!(!own_shaders() || (!run && replay.is_none()));
    let name = match (run, &replay) {
        (true, _) if stub => "held_items_stub",
        (true, _) => "held_items_client",
        (_, Some(_)) => "held_items_replay",
        _ => "held_items_dry",
    };
    let light = Lighting { ambient: 0xFFFFFF, diffuse: 0xFFFFFF, main_light: 0, only_tile: None };
    let base = super::batch5::base_game();
    let (table, post) = super::readings::placeables_with(&base, &[("mg_post", 0), ("mg_card", 0)]);
    let mut files = paint();
    files.push(("mg_post.mdl".into(), post_mdl().into_bytes()));
    files.push(("mg_card.mdl".into(), card_mdl().into_bytes()));
    files.push(("placeables.2da".into(), table.clone().into_bytes()));
    let mut r = Reading::new(name, "ttr01", light, &as_refs(&files));
    // (The men's plain grass everywhere: no rocks or trees.)
    let tiles = r.are.root.list_mut("Tile_List").unwrap();
    let plain = tiles[8].int("Tile_ID").unwrap();
    for t in tiles {
        t.set("Tile_ID", Value::Int(plain));
        t.set("Tile_Orientation", Value::Int(0));
    }
    for s in 0..STATIONS.len() {
        for card in cards(s) {
            r.place(post + 1, card_at(s, card).to_array(), 0.0, &[]);
        }
    }
    let no_post = r.git.clone();
    r.place(post, POST_AT.at(0.0).to_array(), 0.0, &[]);
    let base = r.git.clone();
    let mut empty = base.clone();
    empty.root.set("Placeable List", Value::List(Vec::new()));
    let ogre = |c: &Cast| if c.tag == "h_bodak" { Who::Ogre } else { c.who };
    let ogre_gits = scene(&mut r, &base, &ogre, &SEE_THROUGH);
    // (A figure gone, or a meter away: its place in the list by its tag.)
    let mut without = |tag: &str, off: f32| {
        let (mut git, mut bare) = scene(&mut r, &base, &|c| c.who, &SEE_THROUGH);
        for g in [&mut git, &mut bare] {
            let mut list = g.root.list("Creature List").unwrap().to_vec();
            if off == 0.0 {
                list.retain(|c| c.string("Tag") != Some(tag.as_bytes()));
            }
            for c in list.iter_mut().filter(|c| c.string("Tag") == Some(tag.as_bytes())) {
                let x = c.float("XPosition").unwrap();
                c.set("XPosition", Value::Float(x + off));
            }
            g.root.set("Creature List", Value::List(list));
        }
        (git, bare)
    };
    let rider_gone = without("h_mount", 0.0);
    let rider_off = without("h_mount", -1.0);
    let man_gone = without("h_shield", 0.0);
    // The controls' areas (the client's is made last).
    let swapped =
        SEE_THROUGH.map(|(row, x, y, f, s)| (if row == 70 { 232 } else { 70 }, x, y, f, s));
    let turned = SEE_THROUGH.map(|(row, x, y, f, s)| (row, x, y, f + 90.0, s));
    let item_gits = scene(&mut r, &base, &wrong_item, &swapped);
    let creature_gits = scene(&mut r, &base, &wrong_creature, &turned);
    let posts = [("up", Vec3::Z), ("aside", Vec3::X), ("nearer", Vec3::Y)].map(|(name, way)| {
        r.git = no_post.clone();
        r.place(post, (POST_AT.at(0.0) + way * 0.2).to_array(), 0.0, &[]);
        let moved = r.git.clone();
        (name, scene(&mut r, &moved, &|c| c.who, &SEE_THROUGH))
    });
    let (git, bare) = scene(&mut r, &base, &|c| c.who, &SEE_THROUGH);
    // (The emptied area, the rider's shield still on.)
    let shield_kept = {
        let mut g = bare.clone();
        let full = git.root.list("Creature List").unwrap().to_vec();
        let mut list = g.root.list("Creature List").unwrap().to_vec();
        for c in list.iter_mut().filter(|c| c.string("Tag") == Some(b"h_mount")) {
            let was = full.iter().find(|f| f.string("Tag") == Some(b"h_mount")).unwrap();
            let mut worn = was.list("Equip_ItemList").unwrap().to_vec();
            worn.retain(|e| e.id != RIGHT);
            c.set("Equip_ItemList", Value::List(worn));
        }
        g.root.set("Creature List", Value::List(list));
        g
    };
    r.git = git;
    let settings = format!(
        "{SETTINGS}\t\t[graphics.video.vsync]\n\t\t\tmode = \"off\"\n\t[graphics.framelimiter]\n\
         \t\tenabled = true\n\t\t[graphics.framelimiter.background]\n\t\t\ttarget-fps = 30\n\
         \t\t[graphics.framelimiter.foreground]\n\t\t\ttarget-fps = 30\n\
         \t\t[graphics.framelimiter.non-interactive]\n\t\t\ttarget-fps = 30\n"
    );
    r.save(&enter_script(), &settings);
    let focus = focus(&r.game);
    let (distance, pitch) = SCRIPTED;
    eprintln!(
        "CAMERA the script's {distance} m at {pitch}, field of view {FOV}, about {focus} m over the \
         feet (appearance.2da row {PLAYER}, HEIGHT {}, less {FOCUS_UNDER})",
        focus + FOCUS_UNDER
    );
    let cameras = cameras_of(0.0, FOV, focus, distance, pitch);
    for (s, camera) in cameras.iter().enumerate().take(STATIONS.len()) {
        for card in cards(s) {
            let at = card_at(s, card);
            let ((x, y), area) = centroid(&card_corners(camera, at));
            eprintln!("CARD station {s} at {at}: {x:.2}, {y:.2}, {area:.0} px");
        }
    }
    let dir = r.dir.clone();
    if !run && replay.is_none() {
        server(&mut r);
    }
    if stub {
        let client = run_client(&dir).expect("the client's pictures");
        let shots: usize = client.with.iter().chain(&client.bare).map(Vec::len).sum();
        eprintln!("STAND-IN {shots} pictures, the player's row {:?}", client.row);
        return;
    }
    let Some(gpu) = Gpu::headless() else { panic!("no GPU") };
    let g = &r.game;
    let flail = |default| ("wblfh_t_011.mdl".to_string(), head(g, default));
    let shield = |at| with_node(g, "pmh3", "lforearm", at);
    let tail = |at| with_node(g, "c_bodak", "tail", at);
    // (Each changes one thing of each subject, so one drawing serves them
    // all; every one of these lives in a folder of its own, never the
    // client's.)
    let games: [(&str, Files); 6] = [
        ("own", Vec::new()),
        (
            "rest",
            vec![
                flail(None),
                unscaled(g, "c_goblina"),
                unscaled(g, "pmd0"),
                unscaled(g, "a_da"),
                shield(ON_FOREARM),
                tail(TAIL_HIP),
            ],
        ),
        ("swung", vec![flail(Some("1hreadyr")), shield(IN_HAND), tail(TAIL_ROOT)]),
        ("ground", vec![shield(ON_GROUND)]),
        ("horse", vec![shield(ON_HORSE)]),
        ("head", vec![shield("  parent head_g\n"), reparented(g, "pmh0", "lforearm", "head_g")]),
    ];
    let draw_all =
        |games: &[(&'static str, GameData)], cameras: &[Camera], times: &[f32], to: &str| {
            (games.iter())
                .map(|(name, game)| {
                    let one = |git: &Gff, n: &str| {
                        (0..STATIONS.len())
                            .map(|s| {
                                let to = (dir.as_path(), format!("{name}_{to}_{s}{n}"));
                                draw(&gpu, game, &r.are, git, &cameras[s], times, Some(to))
                            })
                            .collect()
                    };
                    let hands = hands_in(&log_of(&|c| c.who));
                    let (with, bare) = (one(&r.git, ""), one(&bare, "_bare"));
                    (*name, Pictures { with, bare, hands, row: Some(PLAYER) })
                })
                .collect::<Vec<_>>()
        };
    let games: Vec<(&'static str, GameData)> = games
        .into_iter()
        .map(|(name, mut files)| {
            files.push(("placeables.2da".into(), table.clone().into_bytes()));
            (name, game_with(&dir, name, &files))
        })
        .collect();
    // (The last is a control's.)
    let ours = draw_all(&games[..5], &cameras, &PHASES, "at");
    // The rider's shield by place, as it would be drawn there.
    for (name, p) in &ours {
        let c = who("h_mount");
        let green = p.masks(c, &cameras[c.station], true);
        eprintln!(
            "PLACE ({name}) h_mount: green {} to {} around {:?}",
            green.iter().map(Mask::len).min().unwrap(),
            green.iter().map(Mask::len).max().unwrap(),
            middle(&green[0])
        );
    }
    // Where the ground begins in each station's empty picture, and a bit up:
    // above it there is only sky behind a body.
    let sky: Vec<i32> = (0..STATIONS.len())
        .map(|s| {
            let to = (dir.as_path(), format!("empty_at_{s}"));
            let img = &draw(&gpu, &games[0].1, &r.are, &empty, &cameras[s], &[0.0], Some(to))[0];
            let lit = |y: i32| {
                (0..img.width as usize).any(|x| {
                    let i = (y as usize * img.width as usize + x) * 4;
                    img.data[i..i + 3].iter().any(|v| *v > 40)
                })
            };
            let top = (0..img.height as i32).find(|y| lit(*y)).unwrap();
            eprintln!("SKY station {s}: the ground from row {top}");
            top - SHIFT - 4
        })
        .collect();
    if let Some(from) = &replay {
        for (tag, answer) in read("client", &kept(from), &ours, &cameras, &sky) {
            eprintln!("ANSWER {tag}: {answer}");
        }
        return;
    }
    if run {
        let client = run_client(&dir).expect("the client's pictures");
        let log = std::fs::read_to_string(dir.join("user/logs/nwclientLog1.txt")).unwrap();
        for line in log.lines().filter(|l| l.contains("MG_")) {
            eprintln!("{line}");
        }
        for (tag, answer) in read("client", &client, &ours, &cameras, &sky) {
            eprintln!("ANSWER {tag}: {answer}");
        }
        eprintln!("{}", dir.display());
        return;
    }
    // The measure on pictures whose answer is known: Moonglow's, at other
    // times, from a camera a little off (what a fit leaves), standing in
    // for the client's.
    // (Farther off than the cards let by: read without them, as all of
    // these were before there were any.)
    let off = cameras_of(0.0, FOV, focus + 0.02, distance + 0.1, pitch + 0.4);
    let seen = draw_all(&games[..3], &off, &STAND_IN, "off");
    // (Kept as a run keeps its own, and read again from there.)
    let layout = dir.join("as_client");
    std::fs::create_dir_all(&layout).unwrap();
    for (k, (station, bare)) in STAGES.iter().enumerate() {
        let p = &seen[0].1;
        let shots = if *bare { &p.bare[*station] } else { &p.with[*station] };
        for (i, shot) in shots.iter().enumerate() {
            save_png(shot, &layout.join(format!("client_s{}_{i}.png", k + 1)));
        }
    }
    std::fs::create_dir_all(layout.join("user/logs")).unwrap();
    std::fs::write(layout.join("user/logs/nwclientLog1.txt"), log_of(&|c| c.who)).unwrap();
    let again = kept(&layout);
    assert_eq!(again.hands, seen[0].1.hands);
    for (a, b) in
        again.with.iter().chain(&again.bare).zip(seen[0].1.with.iter().chain(&seen[0].1.bare))
    {
        assert!(a.iter().zip(b).all(|(a, b)| a.data == b.data));
    }
    let mut wrong = Vec::new();
    for (k, (name, pictures)) in seen.iter().enumerate() {
        for (tag, answer) in read_without_cards(name, pictures, &ours, &cameras, &sky) {
            eprintln!("ANSWER ({name}) {tag}: {answer}");
            let c = who(tag);
            let on = [drawn_as("own"), drawn_as("rest"), drawn_as("swung")];
            let want: &[&str] = match c.ask {
                Ask::Flail => &["its own pose", AT_REST, "a swing"],
                Ask::Shield if tag == "h_mount" => &["not drawn", &on[1], &on[2]],
                Ask::Shield => &[&on[0], &on[0], &on[0]],
                Ask::Nothing => &["nothing"; 3],
                Ask::Figure => &["the chain's scale", "its own scale", "the chain's scale"],
                Ask::Tail => &["not drawn", "drawn at the hip", "drawn at the root"],
                Ask::Still | Ask::Twin => &[""; 3],
            };
            if answer != want[k] {
                wrong.push(format!("{tag} {name}: {answer}, not {}", want[k]));
            }
        }
    }
    // The cards: pictures from the camera asked, and from one as little off
    // as they let by, are answered as they are without them; from any other
    // camera nothing is, and for that reason.
    let one_camera = |name: &str, cameras: &[Camera]| {
        draw_all(&games[..1], cameras, &STAND_IN, name).pop().unwrap().1
    };
    for (name, cams) in [
        ("camera_asked", cameras.clone()),
        ("camera_near", cameras_of(0.0, FOV, focus + 0.005, distance + 0.02, pitch + 0.05)),
    ] {
        let pictures = one_camera(name, &cams);
        let want = read_without_cards(name, &pictures, &ours, &cameras, &sky);
        let got = read(name, &pictures, &ours, &cameras, &sky);
        for ((tag, got), (_, want)) in got.iter().zip(&want) {
            eprintln!("JUDGE ({name}) {tag}: {got}");
            if got != want || got == NOT_ASKED {
                wrong.push(format!("{name}: {tag}: {got}, not {want}"));
            }
        }
        let mut other = pictures.clone();
        other.row = Some(PLAYER + 1);
        if name == "camera_asked" {
            wrong.extend(lagged(&pictures, &cameras));
            // (And read through: the first picture of each stage from the
            // stage before it, the last from the one after it; then a lag
            // of four stages, which the cards can't tell: each station's
            // emptied pictures those with everything there, and the other
            // way around. No answer may come of it, but that nothing is
            // found of those who hold nothing.)
            let at = |s: usize, bare: bool| STAGES.iter().position(|t| *t == (s, bare)).unwrap();
            for (case, last, by) in [("the stage before", false, 0), ("the stage after", true, 1)] {
                let mut p = pictures.clone();
                for s in 0..4 {
                    for bare in [false, true] {
                        let k = at(s, bare);
                        let j = if by == 0 { k.wrapping_sub(1) } else { k + 1 };
                        let Some(stale) = stage_of(&pictures, j) else { continue };
                        let shots = if bare { &mut p.bare[s] } else { &mut p.with[s] };
                        let i = if last { shots.len() - 1 } else { 0 };
                        shots[i] = stale[i].clone();
                    }
                }
                for (tag, got) in read(case, &p, &ours, &cameras, &sky) {
                    eprintln!("JUDGE (lag, {case}) {tag}: {got}");
                    if !got.is_empty() && got != NOT_ASKED {
                        wrong.push(format!("lag, {case}: {tag}: {got}"));
                    }
                }
            }
            for (case, both) in [("with for bare", true), ("bare for with", false)] {
                let mut p = pictures.clone();
                for s in 0..4 {
                    if both {
                        p.bare[s] = p.with[s].clone();
                    } else {
                        p.with[s] = p.bare[s].clone();
                    }
                }
                for (tag, got) in read(case, &p, &ours, &cameras, &sky) {
                    eprintln!("JUDGE (four stages late, {case}) {tag}: {got}");
                    let fine = match who(tag).ask {
                        Ask::Nothing => got == "nothing",
                        _ => got.is_empty() || got.starts_with("can't tell"),
                    };
                    if !fine {
                        wrong.push(format!("four stages late, {case}: {tag}: {got}"));
                    }
                }
            }
            for (tag, got) in read("another player", &other, &ours, &cameras, &sky) {
                if !got.is_empty() && got != NOT_ASKED {
                    wrong.push(format!("another player: {tag}: {got}"));
                }
            }
            // (The right camera's pictures of another station.)
            let mut other = pictures.clone();
            other.with.swap(0, 1);
            other.bare.swap(0, 1);
            other.with.swap(2, 3);
            other.bare.swap(2, 3);
            for (tag, got) in read("another station", &other, &ours, &cameras, &sky) {
                eprintln!("JUDGE (another station) {tag}: {got}");
                if !got.is_empty() && got != NOT_ASKED {
                    wrong.push(format!("another station: {tag}: {got}"));
                }
            }
        }
    }
    for (name, cams) in [
        ("fov_48_fitted", cameras_of(0.0, FIT_FOV, focus, FITTED.0, FITTED.1)),
        ("focus_0.25_up", cameras_of(0.0, FOV, focus + 0.25, distance, pitch)),
        ("yaw_3_off", cameras_of(3.0, FOV, focus, distance, pitch)),
    ] {
        let pictures = one_camera(name, &cams);
        for s in 0..STATIONS.len() {
            if not_the_camera(name, &pictures, &cameras, s).is_none() {
                wrong.push(format!("{name}: station {s}: taken for the camera asked"));
            }
        }
        for (tag, got) in read(name, &pictures, &ours, &cameras, &sky) {
            eprintln!("JUDGE ({name}) {tag}: {got}");
            if !got.is_empty() && got != NOT_ASKED {
                wrong.push(format!("{name}: {tag}: {got}, not {NOT_ASKED}"));
            }
        }
    }
    // The controls: what is not there must not read as any of the poses.
    let shots = |game: &GameData, git: &Gff, name: String| -> Vec<Vec<Rgba>> {
        (0..STATIONS.len())
            .map(|s| {
                let to = (dir.as_path(), format!("{name}_{s}"));
                draw(&gpu, game, &r.are, git, &off[s], &STAND_IN, Some(to))
            })
            .collect()
    };
    // (A control: its name, its pictures, and what is asked of whom: `None`
    // where nothing is right but to say no answer.)
    type Asked = Vec<(&'static str, Option<&'static str>)>;
    let mut controls: Vec<(String, Pictures, Asked)> = Vec::new();
    let of = |asks: &[Ask]| -> Asked {
        CAST.iter().filter(|c| asks.contains(&c.ask)).map(|c| (c.tag, None)).collect()
    };
    let every = of(&[Ask::Flail, Ask::Shield, Ask::Figure, Ask::Tail]);
    for (name, game, (with, bare)) in
        [("wrong item", &games[5].1, &item_gits), ("wrong creature", &games[1].1, &creature_gits)]
    {
        let file = name.replace(' ', "_");
        // (The log says what the design does: the pictures alone are wrong.)
        let pictures = Pictures {
            with: shots(game, with, format!("{file}_off")),
            bare: shots(game, bare, format!("{file}_off_bare")),
            hands: seen[0].1.hands.clone(),
            row: Some(PLAYER),
        };
        controls.push((name.to_string(), pictures, every.clone()));
    }
    for (name, (git, _)) in &posts {
        let mut pictures = seen[0].1.clone();
        let s = POST_AT.station;
        let to = (dir.as_path(), format!("post_{name}_off_{s}"));
        pictures.with[s] = draw(&gpu, &games[0].1, &r.are, git, &off[s], &STAND_IN, Some(to));
        controls.push((format!("post 0.2 m {name}"), pictures, of(&[Ask::Figure])));
    }
    // What must be can't tell: the pictures changed and the log right, or
    // the log wrong and the pictures right.
    let cannot = Some("can't tell");
    let one = |git: &Gff, s: usize, name: &str, game: &GameData| {
        let to = (dir.as_path(), format!("{name}_off_{s}"));
        draw(&gpu, game, &r.are, git, &off[s], &STAND_IN, Some(to))
    };
    for (name, (git, bare), s, tag) in [
        ("rider absent", &rider_gone, 1, "h_mount"),
        ("rider elsewhere", &rider_off, 1, "h_mount"),
        ("man absent", &man_gone, 0, "h_shield"),
    ] {
        let file = name.replace(' ', "_");
        let mut p = seen[0].1.clone();
        p.with[s] = one(git, s, &file, &games[0].1);
        p.bare[s] = one(bare, s, &format!("{file}_bare"), &games[0].1);
        controls.push((name.into(), p, vec![(tag, cannot)]));
    }
    // The shield never taken off: it is in both pictures (as drawn on the
    // forearm) or in neither (as today), and only the log says so; nothing
    // in his left hand to begin with; no lines of the log at all.
    for (name, k) in [("shield not taken off, drawn", 1), ("shield not taken off", 0)] {
        let mut p = seen[0].1.clone();
        if k == 1 {
            p.with[1] = seen[1].1.with[1].clone();
            p.bare[1] = one(&shield_kept, 1, "shield_kept_bare", &games[1].1);
        }
        let key = (1, true, "h_mount".to_string());
        p.hands.insert(key, (String::new(), "nw_ashto001".into()));
        controls.push((name.into(), p, vec![("h_mount", cannot)]));
    }
    let mut p = seen[0].1.clone();
    p.hands.insert((1, false, "h_mount".into()), ("nw_wblml001".into(), String::new()));
    controls.push(("no shield in his hand".into(), p, vec![("h_mount", cannot)]));
    let mut p = seen[0].1.clone();
    p.hands.clear();
    let shields: Asked = vec![("h_mount", cannot), ("h_foot", cannot), ("h_shield", cannot)];
    controls.push(("no log".into(), p, shields.clone()));
    let black = |p: &mut Pictures, s: usize| {
        for img in p.with[s].iter_mut().chain(&mut p.bare[s]) {
            img.data.fill(0);
        }
    };
    for (name, s, asked) in [
        ("station 0 black", 0, vec!["h_flailh", "h_flaill", "h_mstar", "h_shield"]),
        ("station 1 black", 1, vec!["h_mount", "h_foot"]),
        ("station 2 black", 2, vec!["h_goblin", "h_tanarukk"]),
        ("station 3 black", 3, vec!["h_stinger", "h_bodak"]),
    ] {
        let mut p = seen[0].1.clone();
        black(&mut p, s);
        controls.push((name.into(), p, asked.into_iter().map(|t| (t, cannot)).collect()));
    }
    // The view 9 pixels off, each way (Moonglow's own pictures moved, as
    // the fitted camera has them).
    for (name, d) in [("view 9 px aside", (9, 0)), ("view 9 px down", (0, 9))] {
        let mut p = ours[0].1.clone();
        for shots in p.with.iter_mut().take(4).chain(p.bare.iter_mut().take(4)) {
            for img in shots {
                *img = moved_by(img, d);
            }
        }
        let asked = every.iter().map(|(t, _)| (*t, cannot)).collect();
        controls.push((name.into(), p, asked));
    }
    // The same 8 pixels off: every answer as it is.
    let mut p = ours[0].1.clone();
    for shots in p.with.iter_mut().take(4).chain(p.bare.iter_mut().take(4)) {
        for img in shots {
            *img = moved_by(img, (8, 0));
        }
    }
    let shield_own: &'static str = Box::leak(drawn_as("own").into_boxed_str());
    let asked = vec![
        ("h_flailh", Some("its own pose")),
        ("h_flaill", Some("its own pose")),
        ("h_mstar", Some("its own pose")),
        ("h_stinger", Some("its own pose")),
        ("h_shield", Some(shield_own)),
        ("h_foot", Some(shield_own)),
        ("h_mount", Some("not drawn")),
        ("h_goblin", Some("the chain's scale")),
        ("h_tanarukk", Some("the chain's scale")),
        ("h_bodak", Some("not drawn")),
    ];
    controls.push(("view 8 px aside".into(), p, asked));
    // The bodak's own pictures unlike each other (four of eight lighter by
    // 40, not the first, so that its color is its twin's and the spread
    // alone can stop an answer), with its tail not drawn and drawn at the
    // hip.
    for (name, k) in [("bodak changing", 0), ("bodak changing, tailed", 1)] {
        let mut p = seen[k].1.clone();
        let area = around(who("h_bodak"), &off[3]);
        for img in p.with[3].iter_mut().skip(1).step_by(2) {
            for y in area[2]..area[3] {
                for x in area[0]..area[1] {
                    let i = (y as usize * img.width as usize + x as usize) * 4;
                    for v in &mut img.data[i..i + 3] {
                        *v = v.saturating_add(if *v > 8 { 40 } else { 0 });
                    }
                }
            }
        }
        controls.push((name.into(), p, vec![("h_bodak", cannot)]));
    }
    let mut p = seen[0].1.clone();
    p.with[3] = one(&ogre_gits.0, 3, "ogre", &games[0].1);
    p.bare[3] = one(&ogre_gits.1, 3, "ogre_bare", &games[0].1);
    controls.push(("ogre".into(), p, vec![("h_bodak", None)]));
    let mut unasked: Vec<(&str, &str)> = KNOWN.iter().map(|k| (k.0, k.1)).collect();
    for (name, pictures, asked) in &controls {
        for (tag, answer) in read_without_cards(name, pictures, &ours, &cameras, &sky) {
            let c = who(tag);
            let Some((_, exact)) = asked.iter().find(|a| a.0 == tag) else { continue };
            let pose = !["something else", "can't tell", "drawn elsewhere"].contains(&&*answer);
            let known = KNOWN.iter().find(|k| k.0 == name && k.1 == tag);
            unasked.retain(|u| !(u.0 == name && u.1 == tag));
            let truth = TRUE.contains(&(name.as_str(), tag)).then(|| match c.ask {
                Ask::Shield => drawn_as("own"),
                _ => AT_REST.to_string(),
            });
            let (note, bad) = match (&truth, known, exact) {
                (Some(t), _, _) if *t == answer => (", TRUE".to_string(), false),
                (Some(t), _, _) => (format!(", NOT {t}"), true),
                (None, Some(k), _) if k.2 == answer => (format!(", KNOWN: {}", k.3), false),
                (None, Some(k), _) => (format!(", NOT THE KNOWN ({})", k.2), true),
                (None, None, Some(e)) if *e == answer => (", AS ASKED".to_string(), false),
                (None, None, Some(e)) => (format!(", NOT {e}"), true),
                (None, None, None) if pose => (", A POSE".to_string(), true),
                (None, None, None) => (String::new(), false),
            };
            eprintln!("CONTROL ({name}) {tag}: {answer}{note}");
            if bad {
                wrong.push(format!("control {name}: {tag}: {answer}{note}"));
            }
        }
    }
    for (name, tag) in unasked {
        wrong.push(format!("known, and no control asks it: {name}: {tag}"));
    }
    eprintln!("{}", dir.display());
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// The module in a private server: what every creature holds.
fn server(r: &mut Reading) {
    let ncs = compile(&r.dir, "mg_load", &load_script());
    r.m.set(ResKey::parse("mg_load", ResType::NCS).unwrap(), ncs);
    let mut info = r.m.info().unwrap();
    let kept = info.clone();
    info.root.write(&ifo::MOD_ON_MOD_LOAD, ResRef::from_str("mg_load").unwrap());
    r.m.set_info(&info).unwrap();
    let user = r.dir.join("server");
    r.m.save_as(&ModuleLocation::Archive(user.join("modules/MgServer.mod"))).unwrap();
    r.m.set_info(&kept).unwrap();
    let root = mg_testkit::nwn_root().unwrap();
    let run = mg_testkit::engine::run_server(
        &root,
        &user,
        "MgServer",
        "MG_DONE",
        Duration::from_secs(120),
    )
    .unwrap();
    assert!(run.finished, "{:?}", run.why);
    let lines = run.values("MG_HOLDS");
    for line in &lines {
        eprintln!("MG_HOLDS {line}");
    }
    for c in &CAST {
        let (right, left) = hands_of(c.who);
        let held: Vec<String> = [(4, right), (5, left)]
            .into_iter()
            .filter(|(_, item)| !item.is_empty())
            .map(|(slot, item)| format!("{slot}={item}"))
            .collect();
        for when in ["load", "later", "emptied"] {
            let start = format!("{when} {} ", c.tag);
            if when == "emptied" && goes(c) {
                assert!(!lines.iter().any(|l| l.starts_with(&start)), "{start}");
                continue;
            }
            let line = lines.iter().find(|l| l.starts_with(&start)).expect(c.tag);
            let hands: Vec<&str> = (line.split(' '))
                .filter(|w| ["4=", "5=", "bag="].iter().any(|s| w.starts_with(s)))
                .collect();
            let want = if when == "emptied" { Vec::new() } else { held.clone() };
            assert_eq!(hands, want, "{line}");
            assert!(line.contains(" combat=0 "), "{line}");
        }
    }
}

/// A picture with a station's cards alone, as a camera has them.
fn cards_alone(camera: &Camera, station: usize) -> Rgba {
    let (w, h) = SIZE;
    let mut data = [0, 0, 0, 255].repeat((w * h) as usize);
    for card in cards(station) {
        let c = card_corners(camera, card_at(station, card));
        for y in 0..h {
            for x in 0..w {
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                let side = |i: usize| {
                    let (a, b) = (c[i], c[(i + 1) % 4]);
                    (b.0 - a.0) * (py - a.1) - (b.1 - a.1) * (px - a.0)
                };
                let sides = [0, 1, 2, 3].map(side);
                if sides.iter().all(|s| *s >= 0.0) || sides.iter().all(|s| *s <= 0.0) {
                    let i = (y * w + x) as usize * 4;
                    data[i..i + 3].copy_from_slice(&CARD_COLOR);
                }
            }
        }
    }
    Rgba { width: w, height: h, data }
}

/// The cards, with neither the client nor the GPU: the camera asked is
/// taken; the fitted one of 48 degrees, one 0.25 m higher, one turned 3
/// degrees, another player, another station's and a black picture are not;
/// two cards hidden are let by, three are not. They stand clear of the
/// game's GUI, of the figures and of each other's stations' cards.
#[test]
#[ignore]
fn held_cards() {
    let root = mg_testkit::corpus!();
    let game = GameData::open(&GameInstall::new(&root, None, "en")).unwrap();
    let focus = focus(&game);
    let (distance, pitch) = SCRIPTED;
    let asked = cameras_of(0.0, FOV, focus, distance, pitch);
    let pictures = |cams: &[Camera]| {
        let with: Vec<Vec<Rgba>> =
            (0..STATIONS.len()).map(|s| vec![cards_alone(&cams[s], s)]).collect();
        let bare = with[..4].to_vec();
        Pictures { with, bare, hands: Hands::new(), row: Some(PLAYER) }
    };
    let right = pictures(&asked);
    for s in 0..STATIONS.len() {
        assert_eq!(not_the_camera("asked", &right, &asked, s), None);
    }
    let cameras = |t, f, o, d, p| cameras_of(t, f, focus + o, distance + d, pitch + p);
    for (name, cams) in [
        ("fov 48, fitted", cameras_of(0.0, FIT_FOV, focus, FITTED.0, FITTED.1)),
        ("focus 0.25 m up", cameras(0.0, FOV, 0.25, 0.0, 0.0)),
        ("yaw 3", cameras(3.0, FOV, 0.0, 0.0, 0.0)),
        ("yaw 0.3", cameras(0.3, FOV, 0.0, 0.0, 0.0)),
        ("fov 46", cameras(0.0, 46.0, 0.0, 0.0, 0.0)),
        ("distance 0.1 m more", cameras(0.0, FOV, 0.0, 0.1, 0.0)),
        ("pitch 0.4 more", cameras(0.0, FOV, 0.0, 0.0, 0.4)),
        ("focus 0.05 m up", cameras(0.0, FOV, 0.05, 0.0, 0.0)),
    ] {
        let other = pictures(&cams);
        for s in 0..STATIONS.len() {
            let why =
                not_the_camera(name, &other, &asked, s).unwrap_or_else(|| panic!("{name} {s}"));
            eprintln!("REFUSED ({name}) station {s}: {why}");
        }
    }
    let late = lagged(&right, &asked);
    assert!(late.is_empty(), "{late:?}");
    let mut p = right.clone();
    p.row = Some(6);
    assert!(not_the_camera("another player", &p, &asked, 0).is_some());
    p.row = None;
    assert!(not_the_camera("no player", &p, &asked, 0).is_some());
    for s in 0..STATIONS.len() {
        for t in (0..STATIONS.len()).filter(|t| *t != s) {
            let mut p = right.clone();
            p.with[s] = right.with[t].clone();
            assert!(not_the_camera("another station", &p, &asked, s).is_some(), "{t} as {s}");
        }
        let mut p = right.clone();
        for hidden in 1..=3 {
            let c = card_corners(&asked[s], card_at(s, cards(s)[hidden - 1]));
            let ((x, y), _) = centroid(&c);
            for py in y as usize - 24..y as usize + 24 {
                for px in x as usize - 24..x as usize + 24 {
                    let i = (py * SIZE.0 as usize + px) * 4;
                    p.with[s][0].data[i..i + 3].fill(0);
                }
            }
            assert_eq!(not_the_camera("hidden", &p, &asked, s).is_some(), hidden == 3);
        }
        // Where they stand.
        let frame =
            [SIZE.0 as f32 * 0.1, SIZE.0 as f32 * 0.9, SIZE.1 as f32 * 0.1, SIZE.1 as f32 * 0.7];
        let rect = |c: [(f32, f32); 4]| {
            let x = c.map(|p| p.0);
            let y = c.map(|p| p.1);
            let of = |v: [f32; 4], f: fn(f32, f32) -> f32| v.into_iter().reduce(f).unwrap();
            [of(x, f32::min), of(x, f32::max), of(y, f32::min), of(y, f32::max)]
        };
        let apart = |a: [f32; 4], b: [f32; 4], by: f32| {
            a[1] + by < b[0] || b[1] + by < a[0] || a[3] + by < b[2] || b[3] + by < a[2]
        };
        for card in cards(s) {
            let r = rect(card_corners(&asked[s], card_at(s, card)));
            assert!(
                r[0] > frame[0] && r[1] < frame[1] && r[2] > frame[2] && r[3] < frame[3],
                "{s} {r:?}"
            );
            for c in CAST.iter().filter(|c| c.station == s) {
                let tall = if matches!(c.who, Who::Mounted(_)) { 2.8 } else { 2.4 };
                let at = |x, z| project(&asked[s], c.at(x) + Vec3::Z * z, SIZE.0, SIZE.1);
                let figure = rect([
                    at(c.span.0, 0.0),
                    at(c.span.1, 0.0),
                    at(c.span.0, tall),
                    at(c.span.1, tall),
                ]);
                assert!(
                    apart(r, figure, 8.0),
                    "station {s}: {card} at {r:?}, {} {figure:?}",
                    c.tag
                );
            }
            for t in (0..STATIONS.len()).filter(|t| *t != s) {
                for other in cards(t) {
                    let at = card_at(t, other);
                    if asked[s].view().transform_point3(at).z > -0.1 {
                        continue;
                    }
                    let o = rect(card_corners(&asked[s], at));
                    assert!(
                        apart(r, o, REACH),
                        "station {s}: {card}, station {t}'s {other}: {r:?} {o:?}"
                    );
                }
            }
        }
    }
}
