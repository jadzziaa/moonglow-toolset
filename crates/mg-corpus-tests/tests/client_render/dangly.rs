//! Readings of the game client's dangly meshes (capes, hair, robes'
//! panels, tails) for the animated objects proposal's dangly milestone
//! (`docs/animated-objects-proposal.md`, "Dangly meshes in Composed"): how
//! far a dangly mesh's vertices stray against its `displacement` and
//! their `constraints`, how its `period` and `tightness` move it, and
//! whether it follows its node's animation, the world, or both.
//!
//! The probes are strips of our own (a dangly mesh hung from a node, in
//! ten rows of constraints), on placeables whose `default` animation
//! moves the node, and on a walking creature as a visual effect. The
//! game's lit programs are patched ([`paint_programs`]) so that each
//! picture carries the client's clock and each strip's rows their place
//! in the world, beside a rigid marker that its node carries under the
//! foot; a probe whose node runs east at a steady speed tells the time
//! since the last step ([`Motion::Ramp`]): the reader's pixel is 72 ms
//! (±36) and its times read late by about 10 to 35 ms in the runs limited
//! to 30; at 60 the lateness isn't known (-6 to +56). What is read
//! is each row's offset from where the node has it.
//!
//! The rule the readings settled (2026-11-28, 89.8193.37; Moonglow's
//! `mg_render::dangly` follows it): a vertex of
//! constraint 0 or 255 is fixed; between them it strays at most
//! `displacement` × (1 − c / 255) m and springs back the faster the
//! higher its constraint and the tightness, damped by the period; the
//! node's moving in its model swings it (by the object's walking none
//! could be told: [`reading_dangly_on_a_walker`]);
//! the ratio between the runs limited to 60 and to 30 is about 2,
//! between 1.6 and 2.4 by what is assumed (their own frame counts are
//! unread). `mg_render::dangly` steps by the time passed (in steps of
//! at most 1/120 s), at a speed near what the client's strips give
//! under its frame limiter at 60 (the constants lie within the
//! searches' spread, a check after the fact; how 180 and 2.4 were
//! chosen isn't recorded); the client's own step isn't known. The
//! figures, and whose: the proposal, "Moonglow's rule"
//! (docs/animated-objects-proposal.md).
//!
//! Needs the game and the off-screen display; run by hand:
//! `DISPLAY=$D cargo test -p mg-corpus-tests --release --test client_render reading_dangly -- --ignored --nocapture`.

use super::batch5::program;
use super::readings::{INVISIBLE, Reading, placeables_with, print_log};
use super::*;

/// The strips' texture (painted as the foot's place), the markers' and
/// the clocks' (painted as the client's clock), by their colors.
const STRIP: [u8; 3] = [255, 0, 255];
const MARK: [u8; 3] = [255, 255, 0];
const CLOCK: [u8; 3] = [0, 255, 255];

/// The client's frames at a steady rate (`fps`), not waiting on the
/// off-screen display (as `client_nui.rs`'s `FRAMES`).
fn frames(fps: u32) -> String {
    format!(
        "\t\t[graphics.video.vsync]\n\t\t\tmode = \"off\"\n\t[graphics.framelimiter]\n\
         \t\tenabled = true\n\t\t[graphics.framelimiter.background]\n\t\t\ttarget-fps = {fps}\n\
         \t\t[graphics.framelimiter.foreground]\n\t\t\ttarget-fps = {fps}\n\
         \t\t[graphics.framelimiter.non-interactive]\n\t\t\ttarget-fps = {fps}\n"
    )
}

/// The game's standard include, every lit program's, patched: a fragment
/// of a texture of [`STRIP`]'s color is drawn as its place in the world
/// (red the fraction of its x metres, green of its z, blue half its
/// texture's v: 0 at the strip's foot), one of [`MARK`]'s the same with
/// blue 0.75, and one of [`CLOCK`]'s as the client's clock
/// (`worldtimerTimeOfDay`'s two low bytes as red and green, blue 1).
fn paint_programs(game: &GameData) -> Vec<(&'static str, Vec<u8>)> {
    let src = program(game, "inc_standard");
    let paint = r#"
#if SHADER_TYPE == 2 && NO_TEXTURE != 1 && POSITION_WORLD == 1
void MgPaint(inout vec4 c)
{
    vec4 t = texture2D(texUnit0, vVertexTexCoords);
    int ms = worldtimerTimeOfDay;
    if (t.r > 0.9 && t.g < 0.1 && t.b > 0.9)
        c = vec4(fract(vPosWorld.x), fract(vPosWorld.z), 0.5 * clamp(vVertexTexCoords.y, 0.0, 1.0), 1.0);
    else if (t.r > 0.9 && t.g > 0.9 && t.b < 0.1)
        c = vec4(fract(vPosWorld.x), fract(vPosWorld.z), 0.75, 1.0);
    else if (t.r < 0.1 && t.g > 0.9 && t.b > 0.9)
        c = vec4(float(ms - (ms / 256) * 256) / 255.0, float((ms / 256) - (ms / 65536) * 256) / 255.0, 1.0, 1.0);
}
#endif
"#;
    let head = "#ifndef POSITION_WORLD\n#define POSITION_WORLD 1\n#endif\n";
    let at = src.rfind("void ApplyStandardShader()").expect("ApplyStandardShader");
    let mut src = format!("{head}{}{paint}\n{}", &src[..at], &src[at..]);
    let end = "\tApplyDebugModeOutput(FragmentColor);\n}";
    let at = src.rfind(end).expect("ApplyDebugModeOutput");
    src.insert_str(
        at + end.len() - 1,
        "#if SHADER_TYPE == 2 && NO_TEXTURE != 1 && POSITION_WORLD == 1\n\tMgPaint(FragmentColor);\n#endif\n",
    );
    vec![("inc_standard.shd", src.into_bytes())]
}

/// A probe's dangly settings and what moves its node.
#[derive(Debug, Clone, Copy)]
struct Probe {
    name: &'static str,
    displacement: f32,
    tightness: f32,
    period: f32,
    /// The constraints of the strip's top row and of its foot (a line
    /// between them).
    top: f32,
    foot: f32,
    /// How far below its node the strip's top hangs, metres.
    hang: f32,
    /// How far [`Motion::Step`] moves the node, metres.
    step: f32,
    motion: Motion,
    /// Given to the client compiled by nwnmdlcomp, not as ASCII.
    binary: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Motion {
    /// A step east at 0 s, back at half the loop.
    Step,
    /// East at a steady speed for 2 s, held, back for 2 s, held.
    Sweep,
    /// Still.
    Still,
    /// The time: east at [`RAMP`] m/s from each half loop's start, back at
    /// its end (the probe's marker tells how long since the last step).
    Ramp,
}

/// A probe as `a` (displacement 1, tightness 2, period 4), stepping
/// [`STEP`], hung from its node at its top in the game's own models'
/// sense, 255 at the top and 0 at the foot.
const fn probe(name: &'static str) -> Probe {
    Probe {
        name,
        displacement: 1.0,
        tightness: 2.0,
        period: 4.0,
        top: 255.0,
        foot: 0.0,
        hang: 0.0,
        step: STEP,
        motion: Motion::Step,
        binary: false,
    }
}

/// How far the probes' node moves, metres, and their animation's loop.
const STEP: f32 = 0.3;
const LOOP: f32 = 6.0;
/// The time probe's speed, m/s (0.9 m in each half loop).
const RAMP: f32 = 0.3;
/// The strip: its node's height, its length and width, its rows.
const TOP: f32 = 2.25;
const LENGTH: f32 = 1.0;
const WIDTH: f32 = 0.15;
const ROWS: usize = 10;
/// The marker: under the foot, its middle this far below it.
const MARK_BELOW: f32 = 0.16;

/// A strip of [`LENGTH`] in `rows` rows, `x0`..`x1` wide, from `z_top`
/// down to `z_foot`: its verts, tverts (v 1 at the top, 0 at the foot),
/// faces and constraints (`top` at the top to `foot`).
fn strip_lists(
    x0: f32,
    x1: f32,
    rows: usize,
    [top, foot]: [f32; 2],
    z_top: f32,
    z_foot: f32,
) -> String {
    let mut verts = String::new();
    let mut tverts = String::new();
    let mut constraints = String::new();
    for j in 0..=rows {
        let f = j as f32 / rows as f32;
        let z = z_top + (z_foot - z_top) * f;
        for x in [x0, x1] {
            verts += &format!("    {x} 0 {z}\n");
            tverts += &format!("    {} {} 0\n", if x == x0 { 0.0 } else { 1.0 }, 1.0 - f);
            constraints += &format!("    {}\n", (top + (foot - top) * f).round());
        }
    }
    let mut faces = String::new();
    for j in 0..rows {
        let (a, b, c, d) = (2 * j, 2 * j + 1, 2 * j + 2, 2 * j + 3);
        faces += &format!("    {a} {c} {b} 1 {a} {c} {b} 0\n    {b} {c} {d} 1 {b} {c} {d} 0\n");
    }
    let n = 2 * (rows + 1);
    format!(
        "  verts {n}\n{verts}  tverts {n}\n{tverts}  faces {}\n{faces}  constraints {n}\n{constraints}",
        2 * rows
    )
}

/// A rigid quad `x0`..`x1` by `z0`..`z1` of texture `tex`.
fn quad(name: &str, parent: &str, tex: &str, [x0, x1, z0, z1]: [f32; 4]) -> String {
    format!(
        "node trimesh {name}\n  parent {parent}\n  position 0 0 0\n  orientation 0 0 0 0\n  \
         ambient 1 1 1\n  diffuse 1 1 1\n  specular 0 0 0\n  shininess 1\n  bitmap {tex}\n  \
         render 1\n  shadow 0\n  verts 4\n    {x0} 0 {z0}\n    {x1} 0 {z0}\n    {x1} 0 {z1}\n    \
         {x0} 0 {z1}\n  tverts 4\n    0 0 0\n    1 0 0\n    1 1 0\n    0 1 0\n  faces 2\n    \
         0 1 2 1 0 1 2 0\n    0 2 3 1 0 2 3 0\nendnode\n"
    )
}

/// A probe's model: a root, its node (`{name}_arm`, at [`TOP`]) with the
/// strip hung from it and the marker under the foot, a clock on the
/// root; `classification` and the animation (`anim`, of [`LOOP`]) moving
/// the node by `p.motion`.
fn probe_model(name: &str, p: &Probe, classification: &str, anim: &str) -> String {
    let h = WIDTH / 2.0;
    let foot = -p.hang - LENGTH;
    let dangly = format!(
        "node danglymesh {name}_strip\n  parent {name}_arm\n  position 0 0 0\n  orientation 0 0 0 0\n  \
         ambient 1 1 1\n  diffuse 1 1 1\n  specular 0 0 0\n  shininess 1\n  bitmap mgdstrip\n  \
         render 1\n  shadow 0\n  displacement {}\n  tightness {}\n  period {}\n{}endnode\n",
        p.displacement,
        p.tightness,
        p.period,
        strip_lists(-h, h, ROWS, [p.top, p.foot], -p.hang, foot)
    );
    let mark = quad(
        &format!("{name}_mark"),
        &format!("{name}_arm"),
        "mgdmark",
        [-0.04, 0.04, foot - MARK_BELOW - 0.04, foot - MARK_BELOW + 0.04],
    );
    let clock = quad(&format!("{name}_clock"), name, "mgdclock", [-0.6, -0.4, 0.2, 0.4]);
    let (step, half, jump) = (p.step, LOOP / 2.0, 0.034);
    let keys = match p.motion {
        Motion::Step => format!(
            "    0 0 0 {TOP}\n    {jump} {step} 0 {TOP}\n    {half} {step} 0 {TOP}\n    \
             {b} 0 0 {TOP}\n    {LOOP} 0 0 {TOP}\n",
            b = half + jump
        ),
        Motion::Sweep => format!(
            "    0 0 0 {TOP}\n    2 {step} 0 {TOP}\n    3 {step} 0 {TOP}\n    5 0 0 {TOP}\n    {LOOP} 0 0 {TOP}\n"
        ),
        Motion::Still => format!("    0 0 0 {TOP}\n    {LOOP} 0 0 {TOP}\n"),
        Motion::Ramp => {
            let (end, far) = (half - 0.001, RAMP * (half - 0.001));
            format!(
                "    0 0 0 {TOP}\n    {end} {far} 0 {TOP}\n    {half} 0 0 {TOP}\n    \
                 {e2} {far} 0 {TOP}\n    {LOOP} 0 0 {TOP}\n",
                e2 = LOOP - 0.001
            )
        }
    };
    let count = keys.lines().count();
    format!(
        "newmodel {name}\nsetsupermodel {name} NULL\nclassification {classification}\n\
         setanimationscale 1\nbeginmodelgeom {name}\nnode dummy {name}\n  parent NULL\nendnode\n\
         node dummy {name}_arm\n  parent {name}\n  position 0 0 {TOP}\n  orientation 0 0 0 0\nendnode\n\
         {dangly}{mark}{clock}endmodelgeom {name}\n\
         newanim {anim} {name}\n  length {LOOP}\n  transtime 0\n  animroot {name}\n\
         node dummy {name}\n  parent NULL\nendnode\n\
         node dummy {name}_arm\n  parent {name}\n  positionkey {count}\n{keys}endnode\n\
         doneanim {anim} {name}\ndonemodel {name}\n"
    )
}

/// The time probe (first in each set, west).
const TIME: Probe = Probe { motion: Motion::Ramp, ..probe("time") };

/// How the strips move against their settings, west to east: the time,
/// then `a` (displacement 1, tightness 2, period 4, a step of 0.3 m),
/// its period 2 and 8, its tightness 0.5 and 8, its displacement 0.25,
/// `a` swept and still, and `stock` as the game's body parts have it
/// (displacement 0.04, tightness 4, period 6); each hung 0.2 m below its
/// node, 255 at its top and 0 at its foot.
const PROBES: [Probe; 10] = [
    TIME,
    Probe { hang: 0.2, ..probe("a") },
    Probe { period: 2.0, hang: 0.2, ..probe("p2") },
    Probe { period: 8.0, hang: 0.2, ..probe("p8") },
    Probe { tightness: 0.5, hang: 0.2, ..probe("t05") },
    Probe { tightness: 8.0, hang: 0.2, ..probe("t8") },
    Probe { displacement: 0.25, hang: 0.2, ..probe("d025") },
    Probe { motion: Motion::Sweep, hang: 0.2, ..probe("sweep") },
    Probe { motion: Motion::Still, hang: 0.2, ..probe("still") },
    Probe { displacement: 0.04, tightness: 4.0, period: 6.0, hang: 0.2, ..probe("stock") },
];

/// How far a vertex may stray against its constraint, west to east: the
/// time, then strips of one constraint throughout (0, 64, 127, 128, 192,
/// 255), a strip of 255 at its top to 0 at its foot (`g`), the same
/// compiled by nwnmdlcomp (`gb`), and one of 0 at its top to 255 at its
/// foot hung at its node, compiled (`ab`, as the first batch's `a` was in
/// ASCII); displacement 0.5, a step of 0.6 m, each hung 0.2 m below its
/// node but `ab`.
const LIMITS: [Probe; 10] = [
    TIME,
    limit("u0", 0.0, 0.0),
    limit("u64", 64.0, 64.0),
    limit("u127", 127.0, 127.0),
    limit("u128", 128.0, 128.0),
    limit("u192", 192.0, 192.0),
    limit("u255", 255.0, 255.0),
    limit("g", 255.0, 0.0),
    Probe { binary: true, ..limit("gb", 255.0, 0.0) },
    Probe { binary: true, hang: 0.0, ..limit("ab", 0.0, 255.0) },
];

const fn limit(name: &'static str, top: f32, foot: f32) -> Probe {
    Probe { displacement: 0.5, top, foot, hang: 0.2, step: 0.6, ..probe(name) }
}

/// Where probe `k` stands: its node's rest x is [`REST_X`] east of it
/// (the time probe's [`TIME_X`]), so that what is read stays within the
/// metre the painted fractions tell.
fn probe_x(k: usize) -> f32 {
    10.0 + 2.0 * k as f32
}
const PROBE_Y: f32 = 26.0;
const REST_X: f32 = 0.35;
const TIME_X: f32 = 0.05;

/// What one picture shows of one probe: its marker's x and z fractions,
/// and each row's x fraction less the marker's (metres east, wrapped to
/// the nearest; row 0 the strip's top, [`ROWS`] its foot), medians.
#[derive(Debug, Clone, Default)]
struct Read {
    mark: (f32, f32),
    rows: Vec<Option<f32>>,
}

/// The clock (ms, two low bytes) and each probe's [`Read`], west to east.
/// A probe is found by its marker (a solid patch of the marker's blue),
/// and its rows among the strip's pixels in a window above it, each row
/// by its painted v (blue half the v: 0 at the foot).
fn read_picture(img: &Rgba) -> (Option<u32>, Vec<Read>) {
    let (w, h) = (img.width as usize, img.height as usize);
    let at = |x: usize, y: usize| {
        let i = (y * w + x) * 4;
        [img.data[i], img.data[i + 1], img.data[i + 2]]
    };
    let mut clocks = HashMap::new();
    let is_mark = |x: usize, y: usize| (189..=193).contains(&at(x, y)[2]);
    let mut solid = Vec::new();
    for y in 1..h - 1 {
        for x in 1..w - 1 {
            let [r, g, b] = at(x, y);
            if b == 255 && !(r == 255 && g == 255) {
                *clocks.entry(u32::from(r) | (u32::from(g) << 8)).or_insert(0) += 1;
            }
            if (0..3).all(|dy| (0..3).all(|dx| is_mark(x + dx - 1, y + dy - 1))) {
                solid.push((x, y));
            }
        }
    }
    let clock = clocks.into_iter().max_by_key(|(_, n)| *n).filter(|(_, n)| *n > 20).map(|(c, _)| c);
    solid.sort();
    let mut groups: Vec<Vec<(usize, usize)>> = Vec::new();
    for p in solid {
        match groups.last_mut() {
            Some(g) if p.0 - g.last().unwrap().0 <= 6 => g.push(p),
            _ => groups.push(vec![p]),
        }
    }
    let median = |mut v: Vec<f32>| {
        v.sort_by(f32::total_cmp);
        v.get(v.len() / 2).copied()
    };
    let reads = groups
        .iter()
        .map(|g| {
            let mx = median(g.iter().map(|p| p.0 as f32).collect()).unwrap() as usize;
            let my = median(g.iter().map(|p| p.1 as f32).collect()).unwrap() as usize;
            let fx = median(g.iter().map(|&(x, y)| f32::from(at(x, y)[0]) / 255.0).collect());
            let fz = median(g.iter().map(|&(x, y)| f32::from(at(x, y)[1]) / 255.0).collect());
            let mark = (fx.unwrap(), fz.unwrap());
            let mut rows = vec![Vec::new(); ROWS + 1];
            for y in my.saturating_sub(100)..my {
                for x in mx.saturating_sub(60)..(mx + 60).min(w) {
                    let [r, g, b] = at(x, y);
                    if b > 130 || (r == 0 && g == 0) {
                        continue;
                    }
                    let row = (1.0 - f32::from(b) / 127.5) * ROWS as f32;
                    let j = row.round();
                    if (row - j).abs() <= 0.3 {
                        rows[j as usize].push(f32::from(r) / 255.0);
                    }
                }
            }
            let wrap = |d: f32| d - d.round();
            let rows = rows.into_iter().map(|v| median(v).map(|x| wrap(x - mark.0))).collect();
            Read { mark, rows }
        })
        .collect();
    (clock, reads)
}

/// Runs a set of probes as placeables, `MG_FPS` (30) frames a second,
/// with `WindPower` `MG_WIND` (0), and reports `MG_SHOTS` (300) pictures.
fn run_probes(set: &str, probes: &[Probe]) {
    let _ = mg_testkit::oracle_tool!("nwn_script_comp");
    if probes.iter().any(|p| p.binary) {
        let _ = mg_testkit::oracle_tool!("nwnmdlcomp");
    }
    let base = super::batch5::base_game();
    let fps: u32 = std::env::var("MG_FPS").ok().and_then(|v| v.parse().ok()).unwrap_or(30);
    let wind: i32 = std::env::var("MG_WIND").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
    let shots: usize = std::env::var("MG_SHOTS").ok().and_then(|v| v.parse().ok()).unwrap_or(300);
    let names: Vec<String> = probes.iter().map(|p| format!("mgd_{}", p.name)).collect();
    let rows: Vec<(&str, u8)> = names.iter().map(|n| (n.as_str(), 0)).collect();
    let (table, first) = placeables_with(&base, &rows);
    let compiled = scratch_dir(&format!("client_dangly_{set}_compile"));
    let mut overrides: Vec<(String, Vec<u8>)> =
        paint_programs(&base).into_iter().map(|(n, d)| (n.to_owned(), d)).collect();
    for (tex, rgb) in [("mgdstrip", STRIP), ("mgdmark", MARK), ("mgdclock", CLOCK)] {
        overrides.push((format!("{tex}.tga"), super::part_textures::flat_tga(8, 8, rgb)));
    }
    for (p, n) in probes.iter().zip(&names) {
        let ascii = probe_model(n, p, "character", "default");
        let model = if p.binary {
            super::batch4::nwnmdlcomp(&compiled, n, &ascii)
        } else {
            ascii.into_bytes()
        };
        overrides.push((format!("{n}.mdl"), model));
    }
    overrides.push(("placeables.2da".into(), table.into_bytes()));
    let overrides: Vec<(&str, Vec<u8>)> =
        overrides.iter().map(|(n, d)| (n.as_str(), d.clone())).collect();
    let light = Lighting { ambient: 0x606060, diffuse: 0xC0C0C0, main_light: 0, only_tile: None };
    let mut r = Reading::new(&format!("dangly_{set}_{fps}_{wind}"), "ttr01", light, &overrides);
    r.are.root.set("WindPower", Value::Int(wind));
    for (k, p) in probes.iter().enumerate() {
        let rest = if p.motion == Motion::Ramp { TIME_X } else { REST_X };
        r.place(first + k as u32, [probe_x(k) + rest, PROBE_Y, 0.0], 0.0, &[]);
    }
    let settings = format!("{}{}", super::shadows::settings(), frames(fps));
    r.save(&super::readings::enter(INVISIBLE, (90.0, 14.0, 85.0)), &settings);
    let pictures = common::client_screenshots(&r.dir, "MgScene", shots, Duration::from_millis(0));
    print_log(&r.dir);
    let pictures =
        pictures.unwrap_or_else(|| panic!("no pictures of the client (see {})", r.dir.display()));
    eprintln!("dangly {set} at {fps} fps, wind {wind}: {}", r.dir.display());
    report(&r.dir, &pictures, &probes.iter().map(|p| p.name).collect::<Vec<_>>());
}

/// How a dangly strip moves in the client against its settings and what
/// moves its node: [`PROBES`] as placeables 2 m apart, each strip 1 m
/// long hung from a node 2.25 m up, whose `default` loop of 6 s moves the
/// node 0.3 m east at once at 0 s and back at 3 s (`sweep`: east at
/// 0.15 m/s for 2 s, held, back, held; `still`: never), on a rural field;
/// each picture read ([`read_picture`]) and written as `dangly.tsv`.
///
/// Predicted before the first run (2026-11-28, strips 0 at their top
/// and 255 at their foot hung at their node, no time probe): "the foot is
/// left behind by the step's 0.3 m and swings back, overshooting, about
/// period / 2π times a second (`p2` 0.3 Hz, `a` 0.6 Hz, `p8` 1.3 Hz),
/// each swing smaller by the tightness; `d025` held within 0.125 m and a
/// foot of 128 within 0.25 m; `sweep` trails by a few centimetres while
/// it moves; `still` stands on its marker; `stock` within 0.02 m".
///
/// Seen (89.8193.37): in the first run the foot (255) and the top (0)
/// went with the node at once, the rows between lagged 0.15 to 0.25 m
/// and swung back within a few tenths of a second: not the prediction's
/// sense, which [`reading_dangly_limits`] settled. In the second (these
/// probes, 255 at the top), the middle row (128), metres behind a step by
/// milliseconds after it, the limiter at 60: `a` 0.11 to 0.19 at
/// 69, past its anchor between 69 and 212, 0.11 ahead at 212, 0.04 behind at 356 to 422, at
/// rest from 500; `p2` swings on longer (0.20 ahead, 0.10 behind, 0.09
/// ahead), `p8` barely passes its anchor (0.05), `t05` goes
/// one or two pixels past and back; `t8` against `a` is a ratio of two searched optima on one
/// row (the proposal); every time is as late as [`Motion::Ramp`]'s; `d025` is held
/// within 0.14; `still` never moves and `stock` stays within
/// 0.055. The ratio between the two runs is about 2 (1.6 to 2.4 by what is
/// assumed), their own frame counts unread. `mg_render::dangly`'s
/// stiffness, 180 × tightness × c / 127.5 s⁻², and damping, 2.4 × period
/// s⁻¹, lie within the searches' spread, a check after the fact (the
/// proposal, "Moonglow's rule").
#[test]
#[ignore]
fn reading_dangly_strips() {
    run_probes("strips", &PROBES);
}

/// How far a dangly mesh's vertices stray against their constraint and
/// the displacement: [`LIMITS`] as [`reading_dangly_strips`] runs
/// [`PROBES`].
///
/// Predicted before the run (2026-11-28), from the first run's strips:
/// "either 0 is free and 255 fixed, the top of a strip held only by its
/// being at its node (`u0` then swings most), or both ends are fixed (`u0`
/// and `u255` never move); compiled or ASCII the same".
///
/// Seen (89.8193.37, 30 frames a second): `u0` and `u255` never moved;
/// `u64` lagged 0.35 m behind the 0.6 m step, `u127` and `u128` 0.22,
/// `u192` 0.06 to 0.09 (0.5 × (1 − c / 255): 0.37, 0.25, 0.25, 0.12), the
/// higher the constraint the sooner past the anchor (`u64` at about 275
/// ms, `u127` 140, `u192` 90) and the further past it (0.13, 0.16
/// to 0.21 (the west one the same single picture for 127 and 128),
/// 0.13: `u192` to its limit; times as late as there); `g` and `gb` (0 at the foot fixed,
/// 255 at the top fixed, `gb` compiled by nwnmdlcomp): the proposal's
/// "ASCII or compiled"; `ab` and the first run's `a` not compared.
#[test]
#[ignore]
fn reading_dangly_limits() {
    run_probes("limits", &LIMITS);
}

/// Keeps the pictures and writes `dangly.tsv` in `dir`: per picture and
/// probe, the clock (ms), the marker's x and z fractions and each row's x
/// less the marker's (metres east, empty where unread). Prints a line a
/// picture: the clock and each probe's middle row and foot.
fn report(dir: &Path, pictures: &[(f64, Rgba)], names: &[&str]) {
    let mut tsv = String::from("picture\tclock_ms\tprobe\tmark_x\tmark_z");
    for j in 0..=ROWS {
        tsv += &format!("\trow{j}");
    }
    tsv += "\n";
    for (i, (t, img)) in pictures.iter().enumerate() {
        save_png(img, &dir.join(format!("client_{i}.png")));
        let (clock, reads) = read_picture(img);
        let mut line = format!("picture {i} at {t:.2} s, clock {clock:?}, {} probes:", reads.len());
        let show = |v: Option<f32>| v.map_or("-".to_owned(), |v| format!("{v:+.2}"));
        for (k, read) in reads.iter().enumerate() {
            let name = names.get(k).copied().unwrap_or("?");
            line += &format!(" {name} {}/{}", show(read.rows[ROWS / 2]), show(read.rows[ROWS]));
            tsv += &format!(
                "{i}\t{}\t{name}\t{:.4}\t{:.4}",
                clock.unwrap_or(0),
                read.mark.0,
                read.mark.1
            );
            for v in &read.rows {
                tsv += &v.map_or("\t".to_owned(), |v| format!("\t{v:.4}"));
            }
            tsv += "\n";
        }
        eprintln!("{line}");
    }
    std::fs::write(dir.join("dangly.tsv"), tsv).unwrap();
}

/// The same strip worn as a visual effect by a walking creature: how a
/// dangly mesh follows the world's motion where its node does not move in
/// its model. A bandit (`nw_bandit001`, scripts cleared) walks east and
/// west between x = 12 and 28 at y = 26, waiting 2 s at each end, with
/// [`PROBES`]' `a` strip (its node still, the strip over the bandit's
/// head) on it as a lasting effect on its root (`Imp_Root_M_Node`),
/// `MG_FPS` (30) frames a second, `MG_SHOTS` pictures (150), each read
/// as [`reading_dangly_strips`]'s.
///
/// Predicted before the first run (2026-11-28): "As the bandit walks (about
/// 2 m/s) the foot trails behind it by a steady few centimetres (the
/// world's motion moves it as the node's does in `sweep`), swings past
/// the marker as it stops at each end, and is on its marker while it
/// stands."
///
/// Seen (89.8193.37): in the first run the strip hung in the bandit's
/// head, unread. In the second, in none of 150 pictures (131 clocks) could
/// a swing be told, and one of up to 0.041 m could hide. One strip worn as
/// an effect's root, one walking speed, 30 frames a second, one stop and
/// one turn (which falls between two pictures). The strip was up to
/// 0.078 m from its marker in the table, the whole strip read apart from
/// it alike at all rows (cause inferred: the reader's). That a creature's
/// own dangly parts don't swing by walking is inferred.
#[test]
#[ignore]
fn reading_dangly_on_a_walker() {
    let _ = mg_testkit::oracle_tool!("nwn_script_comp");
    let base = super::batch5::base_game();
    let fps: u32 = std::env::var("MG_FPS").ok().and_then(|v| v.parse().ok()).unwrap_or(30);
    let shots: usize = std::env::var("MG_SHOTS").ok().and_then(|v| v.parse().ok()).unwrap_or(150);
    let mut overrides: Vec<(String, Vec<u8>)> =
        paint_programs(&base).into_iter().map(|(n, d)| (n.to_owned(), d)).collect();
    for (tex, rgb) in [("mgdstrip", STRIP), ("mgdmark", MARK), ("mgdclock", CLOCK)] {
        overrides.push((format!("{tex}.tga"), super::part_textures::flat_tga(8, 8, rgb)));
    }
    // (Above the bandit's head: its top 1 m over the node.)
    let still = Probe { motion: Motion::Still, hang: -1.0, ..PROBES[1] };
    let fx = probe_model("mgd_fxw", &still, "effect", "duration");
    overrides.push(("mgd_fxw.mdl".into(), fx.into_bytes()));
    let rows: [(&str, &[(&str, &str)]); 1] =
        [("MG_DANGLY_W", &[("Imp_Root_M_Node", "mgd_fxw"), ("Type_FD", "D")])];
    let (table, first) = super::animated_objects::effects_with(&base, &rows);
    overrides.push(("visualeffects.2da".into(), table.into_bytes()));
    let overrides: Vec<(&str, Vec<u8>)> =
        overrides.iter().map(|(n, d)| (n.as_str(), d.clone())).collect();
    let light = Lighting { ambient: 0x606060, diffuse: 0xC0C0C0, main_light: 0, only_tile: None };
    let mut r = Reading::new(&format!("dangly_walker_{fps}"), "ttr01", light, &overrides);
    r.are.root.set("WindPower", Value::Int(0));
    let walker =
        super::animated_objects::creature_at(&r, "nw_bandit001", [12.0, 26.0, 0.0], 0.0, "MG_W");
    r.git.root.set("Creature List", Value::List(vec![walker]));
    let body = format!(
        "{INVISIBLE}\n    \
         ApplyEffectToObject(DURATION_TYPE_PERMANENT, EffectVisualEffect({first}), GetObjectByTag(\"MG_W\"));\n    \
         DelayCommand(1.0, Walk(area, GetObjectByTag(\"MG_W\")));"
    );
    let helpers = r#"
void Walk(object area, object w)
{
    AssignCommand(w, ActionMoveToLocation(Location(area, Vector(28.0, 26.0, 0.0), 0.0), FALSE));
    AssignCommand(w, ActionWait(2.0));
    AssignCommand(w, ActionMoveToLocation(Location(area, Vector(12.0, 26.0, 0.0), 0.0), FALSE));
    AssignCommand(w, ActionWait(2.0));
    AssignCommand(w, ActionDoCommand(Walk(area, w)));
}
"#;
    let settings = format!("{}{}", super::shadows::settings(), frames(fps));
    let logged = super::readings::logged(&body);
    let enter = super::animated_objects::entry(helpers, &logged, (90.0, 14.0, 85.0));
    r.save(&enter, &settings);
    let pictures = common::client_screenshots(&r.dir, "MgScene", shots, Duration::from_millis(0));
    print_log(&r.dir);
    let pictures =
        pictures.unwrap_or_else(|| panic!("no pictures of the client (see {})", r.dir.display()));
    eprintln!("dangly on a walker at {fps} fps: {}", r.dir.display());
    report(&r.dir, &pictures, &["walker"]);
}

/// The game's own dangly meshes on walking creatures, as frame sequences
/// to look at beside Moonglow's: Lord Antoine (appearance 417, `c_antoine`:
/// his coat's skirt, `coat_top`, his head, beard and bangs dangly; the
/// game's largest stock displacements on a coat), a manticore (366,
/// `c_manticore`: its tail's tip, displacement 0.1) and a bandit
/// (`nw_bandit001` as it is: a body of parts, its chest, head and biceps
/// dangly at 0.02 to 0.04), each walking east and west between x = 16 and
/// 24 in a lane of its own (y = 24, 27, 30), waiting 2 s at each end;
/// seen from the side and near (`SetCameraFacing(90, 9, 80)`),
/// `MG_SHOTS` pictures (120) as fast as they come.
///
/// Predicted before the run (2026-11-28): "The coat's skirt and the
/// manticore's tail tip trail a few centimetres behind as they walk and
/// swing on past their rest at each stop, coming to rest within about a
/// second; the bandit's parts, held within 1 to 2 cm, show no swing at
/// this distance; nothing moves while they stand."
///
/// Seen (89.8193.37): no swing could be told at this distance, walking
/// or standing: the game's own reaches are a few centimetres (0.02 to
/// 0.1 m of displacement, less by their constraints), and by
/// [`reading_dangly_on_a_walker`] none could be told by walking; that
/// what swings them is their own animations' moving their nodes is
/// inferred.
#[test]
#[ignore]
fn reading_dangly_stock_walkers() {
    let _ = mg_testkit::oracle_tool!("nwn_script_comp");
    let fps: u32 = std::env::var("MG_FPS").ok().and_then(|v| v.parse().ok()).unwrap_or(30);
    let shots: usize = std::env::var("MG_SHOTS").ok().and_then(|v| v.parse().ok()).unwrap_or(120);
    let light = Lighting { ambient: 0x909090, diffuse: 0xC0C0C0, main_light: 0, only_tile: None };
    let mut r = Reading::new(&format!("dangly_stock_{fps}"), "ttr01", light, &[]);
    r.are.root.set("WindPower", Value::Int(0));
    let walkers: [(&str, Option<u16>, f32); 3] = [
        ("MG_ANTOINE", Some(417), 24.0),
        ("MG_MANTICORE", Some(366), 27.0),
        ("MG_BANDIT", None, 30.0),
    ];
    let creatures = walkers
        .iter()
        .map(|(tag, appearance, y)| {
            let mut c =
                super::animated_objects::creature_at(&r, "nw_bandit001", [16.0, *y, 0.0], 0.0, tag);
            if let Some(a) = appearance {
                c.set("Appearance_Type", Value::Word(*a));
            }
            c
        })
        .collect();
    r.git.root.set("Creature List", Value::List(creatures));
    let mut body = format!("{INVISIBLE}\n");
    for (tag, _, y) in &walkers {
        body += &format!("    DelayCommand(1.0, Walk(area, GetObjectByTag(\"{tag}\"), {y:.1}));\n");
    }
    let helpers = r#"
void Walk(object area, object w, float y)
{
    AssignCommand(w, ActionMoveToLocation(Location(area, Vector(24.0, y, 0.0), 0.0), FALSE));
    AssignCommand(w, ActionWait(2.0));
    AssignCommand(w, ActionMoveToLocation(Location(area, Vector(16.0, y, 0.0), 0.0), FALSE));
    AssignCommand(w, ActionWait(2.0));
    AssignCommand(w, ActionDoCommand(Walk(area, w, y)));
}
"#;
    let settings = format!("{}{}", super::shadows::settings(), frames(fps));
    let logged = super::readings::logged(&body);
    r.save(&super::animated_objects::entry(helpers, &logged, (90.0, 9.0, 80.0)), &settings);
    let pictures = common::client_screenshots(&r.dir, "MgScene", shots, Duration::from_millis(0));
    print_log(&r.dir);
    let pictures =
        pictures.unwrap_or_else(|| panic!("no pictures of the client (see {})", r.dir.display()));
    for (i, (t, img)) in pictures.iter().enumerate() {
        save_png(img, &r.dir.join(format!("client_{i}.png")));
        eprintln!("client_{i}.png at {t:.2} s");
    }
    eprintln!("stock walkers at {fps} fps: {}", r.dir.display());
}
