//! Readings of the game client's dangly meshes (capes, hair, robes'
//! panels, tails) for the animated objects proposal's dangly milestone
//! (`docs/animated-objects-proposal.md`, "Dangly meshes in Composed"): how
//! far a dangly mesh's vertices stray against its `displacement` and
//! their `constraints`, how its `period` and `tightness` move it, and
//! whether it follows its node's animation, the world, or both.
//!
//! The probes are strips of our own (a dangly mesh hung from a node,
//! fixed at its top, free at its foot), on placeables whose `default`
//! animation moves the node, and on a walking creature as a visual
//! effect. The game's lit programs are patched ([`paint_programs`]) so
//! that each picture carries the client's clock and each strip its
//! foot's place in the world, beside a rigid marker that its node carries
//! where the foot is at rest: what is read is the foot's offset from where
//! the node has it, by the client's clock.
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
    /// The foot's constraint (the top's is 0, between them a line).
    foot: f32,
    motion: Motion,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Motion {
    /// A step of [`STEP`] east at 0 s, back at half the loop.
    Step,
    /// East at a steady speed for 2 s, held, back for 2 s, held.
    Sweep,
    /// Still.
    Still,
}

/// How far the probes' node moves, metres, and their animation's loop.
const STEP: f32 = 0.3;
const LOOP: f32 = 6.0;
/// The strip: its top's height, its length and width.
const TOP: f32 = 2.25;
const LENGTH: f32 = 1.0;
const WIDTH: f32 = 0.15;
/// The marker: under the foot, its middle this far below it.
const MARK_BELOW: f32 = 0.16;

/// A strip of [`LENGTH`] in `rows` rows, `x0`..`x1` wide, its top at the
/// node: its verts, tverts, faces and constraints (0 at the top to `foot`).
fn strip_lists(x0: f32, x1: f32, rows: usize, foot: f32, z_top: f32, z_foot: f32) -> String {
    let mut verts = String::new();
    let mut tverts = String::new();
    let mut constraints = String::new();
    for j in 0..=rows {
        let f = j as f32 / rows as f32;
        let z = z_top + (z_foot - z_top) * f;
        for x in [x0, x1] {
            verts += &format!("    {x} 0 {z}\n");
            tverts += &format!("    {} {} 0\n", if x == x0 { 0.0 } else { 1.0 }, 1.0 - f);
            constraints += &format!("    {}\n", foot * f);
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
    let dangly = format!(
        "node danglymesh {name}_strip\n  parent {name}_arm\n  position 0 0 0\n  orientation 0 0 0 0\n  \
         ambient 1 1 1\n  diffuse 1 1 1\n  specular 0 0 0\n  shininess 1\n  bitmap mgdstrip\n  \
         render 1\n  shadow 0\n  displacement {}\n  tightness {}\n  period {}\n{}endnode\n",
        p.displacement,
        p.tightness,
        p.period,
        strip_lists(-h, h, 10, p.foot, 0.0, -LENGTH)
    );
    let mark = quad(
        &format!("{name}_mark"),
        &format!("{name}_arm"),
        "mgdmark",
        [-0.04, 0.04, -LENGTH - MARK_BELOW - 0.04, -LENGTH - MARK_BELOW + 0.04],
    );
    let clock = quad(&format!("{name}_clock"), name, "mgdclock", [-0.6, -0.4, 0.2, 0.4]);
    let keys = match p.motion {
        Motion::Step => format!(
            "    0 0 0 {TOP}\n    0.034 {STEP} 0 {TOP}\n    {a} {STEP} 0 {TOP}\n    {b} 0 0 {TOP}\n    {LOOP} 0 0 {TOP}\n",
            a = LOOP / 2.0,
            b = LOOP / 2.0 + 0.034
        ),
        Motion::Sweep => format!(
            "    0 0 0 {TOP}\n    2 {STEP} 0 {TOP}\n    3 {STEP} 0 {TOP}\n    5 0 0 {TOP}\n    {LOOP} 0 0 {TOP}\n"
        ),
        Motion::Still => format!("    0 0 0 {TOP}\n    {LOOP} 0 0 {TOP}\n"),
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

/// The placeable probes, west to east.
const PROBES: [Probe; 10] = [
    Probe {
        name: "a",
        displacement: 1.0,
        tightness: 2.0,
        period: 4.0,
        foot: 255.0,
        motion: Motion::Step,
    },
    Probe {
        name: "p2",
        displacement: 1.0,
        tightness: 2.0,
        period: 2.0,
        foot: 255.0,
        motion: Motion::Step,
    },
    Probe {
        name: "p8",
        displacement: 1.0,
        tightness: 2.0,
        period: 8.0,
        foot: 255.0,
        motion: Motion::Step,
    },
    Probe {
        name: "t05",
        displacement: 1.0,
        tightness: 0.5,
        period: 4.0,
        foot: 255.0,
        motion: Motion::Step,
    },
    Probe {
        name: "t8",
        displacement: 1.0,
        tightness: 8.0,
        period: 4.0,
        foot: 255.0,
        motion: Motion::Step,
    },
    Probe {
        name: "d025",
        displacement: 0.25,
        tightness: 2.0,
        period: 4.0,
        foot: 255.0,
        motion: Motion::Step,
    },
    Probe {
        name: "c128",
        displacement: 1.0,
        tightness: 2.0,
        period: 4.0,
        foot: 128.0,
        motion: Motion::Step,
    },
    Probe {
        name: "sweep",
        displacement: 1.0,
        tightness: 2.0,
        period: 4.0,
        foot: 255.0,
        motion: Motion::Sweep,
    },
    Probe {
        name: "still",
        displacement: 1.0,
        tightness: 2.0,
        period: 4.0,
        foot: 255.0,
        motion: Motion::Still,
    },
    Probe {
        name: "stock",
        displacement: 0.04,
        tightness: 4.0,
        period: 6.0,
        foot: 255.0,
        motion: Motion::Step,
    },
];

/// Where probe `k` stands (its node's rest x is `x + 0.35`, so that the
/// foot stays within the metre the painted fractions tell).
fn probe_x(k: usize) -> f32 {
    10.0 + 2.0 * k as f32
}
const PROBE_Y: f32 = 26.0;
/// Where the node is at rest, east of the placeable's origin (the
/// fraction of the metre the foot is read in).
const REST_X: f32 = 0.35;

/// What one picture shows of one probe: the foot's and the marker's x
/// and z fractions (medians), how many pixels of each.
#[derive(Debug, Clone, Copy, Default)]
struct Read {
    foot: Option<(f32, f32)>,
    mark: Option<(f32, f32)>,
}

/// The clock (ms, two low bytes) and each probe's [`Read`], the probes
/// told apart by their pixels' columns (clusters west to east, `count`
/// of them expected).
fn read_picture(img: &Rgba, count: usize) -> (Option<u32>, Vec<Read>) {
    let (w, h) = (img.width as usize, img.height as usize);
    let mut clocks = HashMap::new();
    // (column, kind, x fraction, z fraction): kind 0 foot, 1 mark.
    let mut px: Vec<(usize, u8, f32, f32)> = Vec::new();
    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) * 4;
            let [r, g, b] = [img.data[i], img.data[i + 1], img.data[i + 2]];
            if b == 255 {
                *clocks.entry(u32::from(r) | (u32::from(g) << 8)).or_insert(0) += 1;
            } else if (189..=193).contains(&b) {
                px.push((x, 1, f32::from(r) / 255.0, f32::from(g) / 255.0));
            } else if b <= 6 && (r > 0 || g > 0) {
                // (The foot's band: v within the strip's last 5%.)
                px.push((x, 0, f32::from(r) / 255.0, f32::from(g) / 255.0));
            }
        }
    }
    let clock = clocks.into_iter().max_by_key(|(_, n)| *n).filter(|(_, n)| *n > 20).map(|(c, _)| c);
    px.sort_by_key(|p| p.0);
    let mut groups: Vec<Vec<(usize, u8, f32, f32)>> = Vec::new();
    for p in px {
        match groups.last_mut() {
            Some(g) if p.0 - g.last().unwrap().0 <= 12 => g.push(p),
            _ => groups.push(vec![p]),
        }
    }
    let median = |v: &mut Vec<f32>| {
        v.sort_by(f32::total_cmp);
        v[v.len() / 2]
    };
    let mut reads: Vec<Read> = groups
        .iter()
        .filter(|g| g.len() >= 4)
        .map(|g| {
            let of = |kind: u8| {
                let (mut xs, mut zs): (Vec<f32>, Vec<f32>) =
                    g.iter().filter(|p| p.1 == kind).map(|p| (p.2, p.3)).unzip();
                (!xs.is_empty()).then(|| (median(&mut xs), median(&mut zs)))
            };
            Read { foot: of(0), mark: of(1) }
        })
        .collect();
    reads.truncate(count);
    (clock, reads)
}

/// How a dangly strip moves in the client against its settings and what
/// moves its node: ten placeables in a row ([`PROBES`], 2 m apart, west
/// to east), each a strip 1 m long hung from a node 2.25 m up, fixed at
/// its top (constraint 0) and free at its foot (255, or 128 for `c128`),
/// whose `default` loop of 6 s moves the node 0.3 m east at once at 0 s
/// and back at 3 s (`sweep`: east at 0.15 m/s for 2 s, held, back, held;
/// `still`: never; `stock` as the game's own body parts have them,
/// displacement 0.04, tightness 4, period 6), on a rural field with `WindPower` `MG_WIND` (0), the
/// client at `MG_FPS` frames a second (30), `MG_SHOTS` pictures (150) as
/// fast as they come, each read ([`read_picture`]) and printed: the
/// client's clock and each probe's foot less its marker, metres east and
/// up (up: about 0.18 m at rest, the marker under the foot).
///
/// Predicted before the run (2026-11-28), from the wiki ("Displacement:
/// about half a metre per unit, times the constraint over 255"; "period
/// up to 59, at 60 it locks") and Moonglow's approximation (a damped
/// spring per vertex in the world, `period` its angular frequency in
/// rad/s, damping ratio tightness / 10): "At each step the foot is left
/// behind by the step's 0.3 m (`a`: 0.3 m west of the marker) and swings
/// back, overshooting, about period / 2π times a second (`p2` 0.3 Hz,
/// `a` 0.6 Hz, `p8` 1.3 Hz), each swing smaller by the tightness (`t05`
/// rings for seconds, `t8` comes back without overshooting); `d025` is
/// held within 0.125 m and `c128` within 0.25 m (no difference to `a`
/// for a 0.3 m step but its reach); `sweep` trails by a steady few
/// centimetres while it moves; `still` and every probe between steps
/// stand on their markers; `stock` is held within 0.02 m; the same at 60
/// frames a second."
#[test]
#[ignore]
fn reading_dangly_strips() {
    let _ = mg_testkit::oracle_tool!("nwn_script_comp");
    let base = super::batch5::base_game();
    let fps: u32 = std::env::var("MG_FPS").ok().and_then(|v| v.parse().ok()).unwrap_or(30);
    let wind: i32 = std::env::var("MG_WIND").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
    let shots: usize = std::env::var("MG_SHOTS").ok().and_then(|v| v.parse().ok()).unwrap_or(150);
    let names: Vec<String> = PROBES.iter().map(|p| format!("mgd_{}", p.name)).collect();
    let rows: Vec<(&str, u8)> = names.iter().map(|n| (n.as_str(), 0)).collect();
    let (table, first) = placeables_with(&base, &rows);
    let mut overrides: Vec<(String, Vec<u8>)> =
        paint_programs(&base).into_iter().map(|(n, d)| (n.to_owned(), d)).collect();
    for (tex, rgb) in [("mgdstrip", STRIP), ("mgdmark", MARK), ("mgdclock", CLOCK)] {
        overrides.push((format!("{tex}.tga"), super::part_textures::flat_tga(8, 8, rgb)));
    }
    for (p, n) in PROBES.iter().zip(&names) {
        overrides
            .push((format!("{n}.mdl"), probe_model(n, p, "character", "default").into_bytes()));
    }
    overrides.push(("placeables.2da".into(), table.into_bytes()));
    let overrides: Vec<(&str, Vec<u8>)> =
        overrides.iter().map(|(n, d)| (n.as_str(), d.clone())).collect();
    let light = Lighting { ambient: 0x606060, diffuse: 0xC0C0C0, main_light: 0, only_tile: None };
    let mut r = Reading::new(&format!("dangly_strips_{fps}_{wind}"), "ttr01", light, &overrides);
    r.are.root.set("WindPower", Value::Int(wind));
    for k in 0..PROBES.len() {
        r.place(first + k as u32, [probe_x(k) + REST_X, PROBE_Y, 0.0], 0.0, &[]);
    }
    let settings = format!("{}{}", super::shadows::settings(), frames(fps));
    r.save(&super::readings::enter(INVISIBLE, (90.0, 14.0, 85.0)), &settings);
    let pictures = common::client_screenshots(&r.dir, "MgScene", shots, Duration::from_millis(0));
    print_log(&r.dir);
    let pictures =
        pictures.unwrap_or_else(|| panic!("no pictures of the client (see {})", r.dir.display()));
    eprintln!("dangly strips at {fps} fps, wind {wind}: {}", r.dir.display());
    report(&r.dir, &pictures, &PROBES.map(|p| p.name));
}

/// Prints each picture's clock and each probe's foot less its marker,
/// keeps the pictures, and writes `dangly.tsv` (picture, clock ms, probe,
/// east, up) in `dir`.
fn report(dir: &Path, pictures: &[(f64, Rgba)], names: &[&str]) {
    let mut tsv = String::from("picture\tclock_ms\tprobe\teast_m\tup_m\n");
    for (i, (t, img)) in pictures.iter().enumerate() {
        save_png(img, &dir.join(format!("client_{i}.png")));
        let (clock, reads) = read_picture(img, names.len());
        let mut line = format!("picture {i} at {t:.2} s, clock {clock:?}:");
        for (name, read) in names.iter().zip(&reads) {
            if let (Some(f), Some(m)) = (read.foot, read.mark) {
                // (Fractions of a metre: the nearest unwrapping.)
                let wrap = |d: f32| d - d.round();
                let east = wrap(f.0 - m.0);
                let up = wrap(f.1 - m.1);
                line += &format!(" {name} {east:+.3},{up:+.3}");
                tsv += &format!("{i}\t{}\t{name}\t{east:.4}\t{up:.4}\n", clock.unwrap_or(0));
            } else {
                line += &format!(" {name} -");
            }
        }
        eprintln!("{line}");
    }
    std::fs::write(dir.join("dangly.tsv"), tsv).unwrap();
}

/// The same strip worn as a visual effect by a walking creature: how a
/// dangly mesh follows the world's motion where its node does not move in
/// its model. A bandit (`nw_bandit001`, scripts cleared) walks east and
/// west between x = 12 and 28 at y = 26, waiting 2 s at each end, with
/// [`PROBES`]' `a` strip (its node still) on it as a lasting effect on
/// its root (`Imp_Root_M_Node`), `MG_FPS` (30) frames a second,
/// `MG_SHOTS` pictures (150), each read and printed as
/// [`reading_dangly_strips`]'s.
///
/// Predicted before the run (2026-11-28): "As the bandit walks (about
/// 2 m/s) the foot trails behind it by a steady few centimetres (the
/// world's motion moves it as the node's does in `sweep`), swings past
/// the marker as it stops at each end, and is on its marker while it
/// stands."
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
    let still = Probe { motion: Motion::Still, ..PROBES[0] };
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
