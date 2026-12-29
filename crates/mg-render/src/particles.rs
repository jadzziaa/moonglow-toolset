//! Particle emitters, simulated on the CPU and drawn as billboards. What
//! the wiki's emitter page and the game's models say:
//!
//! - Fountain emitters spawn `birthrate` particles a second from a
//!   `xsize` × `ysize` cm rectangle, along the emitter's +Z within a cone of
//!   `spread` radians, at `velocity` plus up to `randvel` m/s (a `trail`
//!   spawntype: `birthrate` a metre the emitter moves); Single ones keep one
//!   particle; Explosion ones spawn `birthrate` at once when their
//!   `detonate` key passes.
//! - Point-to-point emitters (`p2p`) send particles to their reference
//!   child: Bezier ones (`p2p_sel` 1) along a curve with `p2p_bezier2`/`3`
//!   tangents on Z, taking `combinetime` seconds (else their life); Gravity
//!   ones (`p2p_sel` 0) pulled at `grav` m/s², keeping `drag` of their speed
//!   a second (1: all, so they overshoot and swing back), gone within
//!   `threshold` of the target.
//! - Lightning emitters draw a jagged bolt to their reference child, struck
//!   anew every `lightningdelay` seconds: `lightningsubdiv` (else
//!   `birthrate`) halvings, each bend up to `lightningscale` × a fifth of its
//!   segment, the end within `lightningradius` of the target.
//! - `Linked` particles are drawn as one strip through them in birth order.
//! - Chunk emitters throw models (`chunkName`) instead of quads, at the
//!   models' own size whatever the emitter's (read in the client,
//!   `reading_chunk_size`: chunks of sizes 0.25, 0.5 and 1 alike), each born facing as its emitter does and turning about the
//!   emitter's z at `particlerot` radians a second, anticlockwise seen from
//!   above (read in the client, `reading_chunk_spin`: a chunk a second
//!   at 0.25 rose as a stair turning 14° a step, a still one turned 14° a
//!   second; [`Particles::chunks`]). An emitter turned off the upright was
//!   not read.
//! - Particles live `lifeexp` seconds, fall with `mass` (× 9.8 m/s²; negative
//!   rises), spin `particlerot` radians a second (read in the client:
//!   `reading_particle_spin_and_order`), and go from `colorstart`,
//!   `alphastart` and `sizestart` (metres) to the end values. Textures are
//!   `xgrid` × `ygrid` flip-books played from `framestart` to `frameend` at
//!   `fps` (from a random frame with the `random` flag).
//! - `inherit` particles are kept in their emitter's space: they move
//!   with it, its node turned by the model's animation or its object
//!   walking. `inherit_local` ones move with the model the emitter is in
//!   (its object walking, turning or dragged), but not with the emitter's
//!   own node as the animation moves it. Read in the client
//!   (`reading_kept_particle_flags`): the elemental shield's emitters,
//!   which a dummy turns once a second, leave an even ring of fire with
//!   `inherit_local` (as shipped) or neither flag, and two bright spots
//!   that go round with `inherit`, its text or binary alike. With both
//!   flags (not read) `inherit` is taken. Others stay where they were
//!   born, but a looping Single emitter's one particle, which never dies
//!   and stays at its emitter.
//! - A simulation stopped ([`Particles::stop`]: its model gone) makes no
//!   more, and those it has live out their lives.
//! - `bounce` particles bounce off the ground ([`Particles::ground`]),
//!   keeping 0.8 of their speed along it and 0.8 × `bounce_co` of their
//!   speed off it, until they come to rest.
//! - `m_isTinted` particles take the light at their emitter
//!   ([`ParticleBatch::tint`]).
//!
//! Measured in the client (`client_render.rs`, `particles_look`): the
//! gravity, bouncing, tinting, and that the three-stop values (`colorMid`,
//! `alphaMid`, `sizeMid`, `percentStart`/`Mid`/`End`) change nothing the
//! client draws, so they are not used. `twosidedtex` shows the backs of
//! `Billboard_to_World_Z` and `Billboard_to_Local_Z` particles. Upright
//! `Aligned_to_World_Z` particles turn to the eye. The drag and Bezier
//! details and the lightning shape are guesses from the wiki's descriptions.
//! Wind (`affectedByWind`), `splat`, `deadspace`, `inheritvel` and `inherit_part`
//! are not simulated.

use std::sync::{Arc, OnceLock};

use glam::{Mat4, Quat, Vec2, Vec3};
use mg_mdl::{AnimNode, Animation, Model, NodeKind};

use crate::anim::{sample_into, sample_one};

/// How a batch of particles blends.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ParticleBlend {
    /// Alpha blending, an emitter's particles in the order they were
    /// born (as the client draws them).
    Normal,
    /// Added to what is behind ("Lighten"): black is transparent.
    Lighten,
    /// Cut out at half alpha.
    PunchThrough,
}

/// A particle vertex, in world space.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct ParticleVertex {
    pub pos: [f32; 3],
    pub uv: [f32; 2],
    /// Gamma-space colour and alpha.
    pub color: [f32; 4],
    /// Its draw's softness, where Moonglow's own shader fades it where it
    /// meets what is behind (the batch's [`ParticleBatch::softness`], set
    /// by the renderer as it draws; 0: not faded).
    pub softness: f32,
}

impl ParticleVertex {
    pub const LAYOUT: wgpu::VertexBufferLayout<'static> = wgpu::VertexBufferLayout {
        array_stride: std::mem::size_of::<ParticleVertex>() as u64,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &wgpu::vertex_attr_array![
            0 => Float32x3, 1 => Float32x2, 2 => Float32x4, 3 => Float32
        ],
    };
}

/// Quads (six vertices each) of one emitter, ready to draw.
#[derive(Debug, Clone, PartialEq)]
pub struct ParticleBatch {
    pub texture: Option<String>,
    pub blend: ParticleBlend,
    pub render_order: u32,
    pub vertices: Vec<ParticleVertex>,
    /// For tinted emitters (`m_isTinted`), where the emitter is (world
    /// space): the renderer multiplies the colours by the scene's light
    /// there, the same for every particle.
    pub tint: Option<Vec3>,
    /// How sharply its particles fade where they meet what lies behind
    /// them (the game's `particleSoftness`, a metre's inverse): read from
    /// the client, 10 over the larger of the emitter's `sizeStart` and
    /// `sizeEnd` (a particle fades over its last tenth), at either shader
    /// quality; 0 for the emitters the client lays along an axis
    /// (`Billboard_to_Local_Z`, `Billboard_to_World_Z`), while lightning
    /// uses `sizeEnd` 0 for its end size in [`softness`].
    pub softness: f32,
}

/// [`ParticleBatch::softness`] for an emitter of these sizes and render
/// mode (`soft_particles_in_the_client`: 40 at 0.25 m, 20 at 0.5, 10 at
/// 1, 5 at 2; a growing or shrinking emitter's by its larger size).
pub fn softness(size_start: f32, size_end: f32, render: &str) -> f32 {
    soft(size_start, size_end, Render::of(render))
}

/// [`softness`], of a render mode read already.
fn soft(size_start: f32, size_end: f32, render: Render) -> f32 {
    let size = size_start.max(size_end);
    let laid = matches!(render, Render::BillboardToLocalZ | Render::BillboardToWorldZ);
    if laid || size <= 0.0 { 0.0 } else { 10.0 / size }
}

/// How an emitter makes its particles (`update`, any case).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Update {
    Fountain,
    Single,
    Explosion,
    Lightning,
    /// A word that is none of them: no particles.
    Other,
}

impl Update {
    fn of(word: &str) -> Update {
        match word.to_ascii_lowercase().as_str() {
            "fountain" => Update::Fountain,
            "single" => Update::Single,
            "explosion" => Update::Explosion,
            "lightning" => Update::Lightning,
            _ => Update::Other,
        }
    }
}

/// How an emitter's particles are drawn (`render`, any case).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Render {
    /// Facing the camera (`Normal`, and any word that is none of the
    /// others).
    Normal,
    Linked,
    MotionBlur,
    AlignedToWorldZ,
    BillboardToLocalZ,
    BillboardToWorldZ,
    AlignedToParticleDir,
}

impl Render {
    fn of(word: &str) -> Render {
        match word.to_ascii_lowercase().as_str() {
            "linked" => Render::Linked,
            "motion_blur" => Render::MotionBlur,
            "aligned_to_world_z" => Render::AlignedToWorldZ,
            "billboard_to_local_z" => Render::BillboardToLocalZ,
            "billboard_to_world_z" => Render::BillboardToWorldZ,
            "aligned_to_particle_dir" => Render::AlignedToParticleDir,
            _ => Render::Normal,
        }
    }
}

/// An emitter's blend (`blend`, any case).
fn blend_of(word: &str) -> ParticleBlend {
    match word.to_ascii_lowercase().as_str() {
        "lighten" => ParticleBlend::Lighten,
        "punch-through" | "punchthrough" => ParticleBlend::PunchThrough,
        _ => ParticleBlend::Normal,
    }
}

/// An emitter's parameters of one number, by their place in [`NAMES`]:
/// each one's rest value is found once, as the simulation is made
/// ([`EmitterSim::rest`]), not by its name thirty times an emitter a
/// frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
enum P {
    BounceCo,
    LifeExp,
    Mass,
    LightningDelay,
    LightningRadius,
    LightningSubdiv,
    Birthrate,
    LightningScale,
    Bezier2,
    Bezier3,
    CombineTime,
    Grav,
    Drag,
    Threshold,
    XSize,
    YSize,
    Spread,
    Velocity,
    RandVel,
    SizeStart,
    SizeEnd,
    AlphaStart,
    AlphaEnd,
    SizeStartY,
    SizeEndY,
    ParticleRot,
    BlurLength,
    Fps,
    FrameStart,
    FrameEnd,
}

/// The parameters' names, as a model and its animations have them.
const NAMES: [&str; 30] = [
    "bounce_co",
    "lifeexp",
    "mass",
    "lightningdelay",
    "lightningradius",
    "lightningsubdiv",
    "birthrate",
    "lightningscale",
    "p2p_bezier2",
    "p2p_bezier3",
    "combinetime",
    "grav",
    "drag",
    "threshold",
    "xsize",
    "ysize",
    "spread",
    "velocity",
    "randvel",
    "sizestart",
    "sizeend",
    "alphastart",
    "alphaend",
    "sizestart_y",
    "sizeend_y",
    "particlerot",
    "blurlength",
    "fps",
    "framestart",
    "frameend",
];

/// The inverse of `m`, where it has one: not of a place scaled to
/// nothing (glam's would be of infinities and NaNs).
fn inverse_of(m: Mat4) -> Option<Mat4> {
    (m.determinant() != 0.0).then(|| m.inverse()).filter(|i| i.is_finite())
}

#[derive(Debug, Clone)]
struct Particle {
    /// World space, or the emitter's space for inheriting emitters (an
    /// `inherit_local` one's moved back as the emitter moves in its
    /// model: [`EmitterSim::last_node`]).
    pos: Vec3,
    /// Where it was born (same space), for Bezier paths.
    origin: Vec3,
    vel: Vec3,
    age: f32,
    life: f32,
    frame0: f32,
}

#[derive(Debug, Clone)]
struct EmitterSim {
    node: usize,
    /// Model nodes sharing this name, including this emitter and any dummies.
    peers: Option<Arc<[usize]>>,
    /// The reference child that point-to-point and lightning emitters aim at.
    target: Option<usize>,
    /// What the emitter's words say, read once.
    update: Update,
    render: Render,
    blend: ParticleBlend,
    /// A chunk emitter's model, lower case.
    chunk: Option<String>,
    /// Each parameter's value at rest (its first; `None`: the model has
    /// none), by its place in [`NAMES`]; and the start and end colors.
    rest: [Option<f32>; NAMES.len()],
    colors: [Option<Vec3>; 2],
    /// Where the emitter was at the last update whose place has an
    /// inverse (a looping Single emitter's particle goes with it).
    last_world: Option<Mat4>,
    /// Where the emitter was in its model at the last update whose place
    /// there has an inverse (an `inherit_local` emitter's particles stay
    /// where they are in the model).
    last_node: Option<Mat4>,
    particles: Vec<Particle>,
    /// Fractional particles owed.
    owed: f32,
    last_time: Option<f32>,
    /// World position at the last update (trail emitters).
    last_pos: Option<Vec3>,
    /// Lightning: the current bolt (world space) and its age.
    bolt: Vec<Vec3>,
    bolt_age: f32,
}

/// A chunk particle: a model to draw where it is.
#[derive(Debug, Clone, PartialEq)]
pub struct Chunk {
    /// The model (`chunkName`), lower case.
    pub model: String,
    pub transform: Mat4,
}

/// A point on a cubic Bezier curve.
fn bezier(p0: Vec3, p1: Vec3, p2: Vec3, p3: Vec3, u: f32) -> Vec3 {
    let v = 1.0 - u;
    p0 * (v * v * v) + p1 * (3.0 * v * v * u) + p2 * (3.0 * v * u * u) + p3 * (u * u * u)
}

/// A small, deterministic random source.
#[derive(Debug, Clone)]
struct Rng(u64);

impl Rng {
    fn seeded(seed: u64) -> Self {
        // SplitMix64 separates nearby seeds. Zero would leave the generator stuck.
        let mut z = seed.wrapping_add(SEED);
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        Self((z ^ (z >> 31)) | 1)
    }

    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }
    fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.next()
    }
}

/// What a bounce keeps of a particle's speed (along the ground; off it,
/// times `bounce_co` too), measured in the client.
const BOUNCE_KEEP: f32 = 0.8;

/// A mixed model draws random numbers for sprites and chunks in emitter
/// order. After the first sprite restart, keep the original sprite emitters
/// advancing on the chunks' stream, and give the visible sprites their own.
/// Even a fractional birth can change which numbers the next chunk draws.
#[derive(Debug, Clone)]
struct RestartedSprites {
    original: Vec<(usize, EmitterSim)>,
    rng: Rng,
}

/// One cursor per simulation. A loop step describes the animation's
/// travel for detonations. A sample numbers a whole particle update.
#[derive(Debug, Clone)]
enum LastStep {
    Ordinary,
    Loop(u64),
    Sample(Box<Sample>),
}

/// The pose and the keyed emitter parameters can be sampled again from
/// these coordinates, even after the clock has dropped the sample.
#[derive(Debug, Clone, Default)]
struct Sample {
    number: u64,
    animation: Option<String>,
    time: f32,
}

/// The simulations of one model across views. A view can drop its
/// particles without ending another view's trail.
#[derive(Debug, Default)]
pub struct SimulationGroup(OnceLock<Arc<()>>);

impl SimulationGroup {
    /// A new independent [seeded simulation](Particles::new_seeded) in this group.
    pub fn seeded(&self, model: &Model, seed: u64) -> Particles {
        let mut sim = Particles::new_seeded(model, seed);
        sim.group = Some(self.0.get_or_init(Arc::default).clone());
        sim
    }

    /// No view still holds a simulation or a clone of one.
    pub fn is_empty(&self) -> bool {
        self.0.get().is_none_or(|owner| Arc::strong_count(owner) == 1)
    }
}

/// The particles of one model instance.
#[derive(Debug, Clone)]
pub struct Particles {
    emitters: Vec<EmitterSim>,
    rng: Rng,
    restarted: Option<Box<RestartedSprites>>,
    last_step: LastStep,
    group: Option<Arc<()>>,
    /// The height `bounce` particles bounce at (world space): the ground
    /// under the object; 0 unless set.
    pub ground: f32,
    /// Stopped ([`Particles::stop`]): no more are born.
    stopped: bool,
}

/// Open at the previous sample, closed at this one. On a loop, zero and
/// the end are crossed together, once on arrival and never on departure.
fn crossed(last: f32, now: f32, key: f32, travel: Option<f32>, length: f32) -> bool {
    let (last, now, key) = if let Some(travel) = travel {
        if travel == 0.0 || length <= 0.0 || !length.is_finite() || !key.is_finite() {
            return false;
        }
        // A key rounded just past the end still belongs to the wrap.
        let key = key.clamp(0.0, length);
        if travel.abs() >= length {
            return true;
        }
        // Measure the phase in the direction the loop traveled.
        let phase = |t: f32| {
            if t == length {
                0.0
            } else if travel < 0.0 {
                -t
            } else {
                t
            }
        };
        (phase(last), phase(now), phase(key))
    } else {
        (last, now, key)
    };
    if last <= now { last < key && key <= now } else { key > last || key <= now }
}

/// Only repeated names need a branch lookup. Group their indices once,
/// preserving the model order used by the simulation's random stream.
fn group_emitters(model: &Model, emitters: &mut [EmitterSim]) {
    let Some(first) = emitters.first() else { return };
    if emitters.len() == 1
        && !model.nodes.iter().enumerate().any(|(i, n)| {
            i != first.node && n.name.eq_ignore_ascii_case(&model.nodes[first.node].name)
        })
    {
        return;
    }
    let mut names = std::collections::HashMap::<_, Vec<usize>>::new();
    for e in emitters.iter() {
        names.entry(model.nodes[e.node].name.to_ascii_lowercase()).or_default();
    }
    let mut name = String::new();
    for (i, n) in model.nodes.iter().enumerate() {
        name.clear();
        name.push_str(&n.name);
        name.make_ascii_lowercase();
        if let Some(group) = names.get_mut(&name) {
            group.push(i);
        }
    }
    for group in names.into_values().filter(|g| g.len() > 1) {
        let peers: Arc<[usize]> = group.into();
        for &i in &*peers {
            if let Ok(j) = emitters.binary_search_by_key(&i, |e| e.node) {
                emitters[j].peers = Some(peers.clone());
            }
        }
    }
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum Branch {
    Partial,
    Full,
}

/// Compare parent names up to the roots, which may name different models.
fn parent_path(
    model: &Model,
    mut p: Option<usize>,
    a: &Animation,
    mut q: Option<usize>,
    may_skip: impl Fn(&mg_mdl::Node) -> bool,
) -> Option<Branch> {
    let mut fit = Branch::Full;
    for _ in 0..model.nodes.len() {
        let Some(ancestor) = q.and_then(|j| a.nodes.get(j)) else { return Some(Branch::Partial) };
        let parent = model.nodes.get(p?)?;
        // A clip may start at a named group instead of the model root.
        let root = ancestor.parent.is_none()
            && !model.node(&ancestor.name).is_some_and(|j| model.nodes[j].parent.is_some());
        if parent.parent.is_none() {
            return root.then_some(fit);
        }
        if !root && parent.name.eq_ignore_ascii_case(&ancestor.name) {
            let Some(next) = ancestor.parent else { return Some(fit) };
            q = Some(next);
        } else if may_skip(parent) {
            fit = Branch::Partial;
        } else {
            return None;
        }
        p = parent.parent;
    }
    None
}

/// Only skip a group when the clip leaves it out. The compiler can reuse
/// the part of a like-named group on another branch, so check its path too.
fn branch(model: &Model, i: usize, a: &Animation, track: &AnimNode) -> Option<Branch> {
    parent_path(model, model.nodes[i].parent, a, track.parent, |parent| {
        !a.nodes.iter().any(|n| {
            n.parent.is_some()
                && n.name.eq_ignore_ascii_case(&parent.name)
                // An emitter can itself share the missing group's name.
                && (n.part == parent.part || !n.name.eq_ignore_ascii_case(&track.name))
                && parent_path(model, parent.parent, a, n.parent, |_| false) == Some(Branch::Full)
        })
    })
}

/// Resolve one emitter within one clip, before combining layers.
fn anim_node<'a>(model: &Model, e: &EmitterSim, a: &'a Animation) -> Option<&'a AnimNode> {
    let node = &model.nodes[e.node];
    let mut named = a.nodes.iter().filter(|x| x.name.eq_ignore_ascii_case(&node.name));
    let Some(peers) = &e.peers else { return named.next() };
    // Try an exact match before considering other candidates. This also
    // avoids searching the other branches on ordinarily numbered models.
    let number = node.part.filter(|&p| p >= 0);
    if number.is_some()
        && let Some(t) = named
            .clone()
            .find(|t| t.part == number && branch(model, e.node, a, t) == Some(Branch::Full))
    {
        return Some(t);
    }
    let mut numbered = None;
    let mut partial = None;
    for t in named.clone() {
        let Some(fit) = branch(model, e.node, a, t) else { continue };
        // A compiler can give several tracks the first node's part. Only
        // trust a number when it identifies a compatible branch uniquely.
        let part = t.part.filter(|&p| p >= 0);
        if part.is_some()
            && part != number
            && peers
                .iter()
                .any(|&i| model.nodes[i].part == part && branch(model, i, a, t).is_some())
            && named.clone().filter(|other| other.part == part).nth(1).is_none()
        {
            continue;
        }
        if fit == Branch::Full {
            return Some(t);
        }
        if number.is_some() && number == part {
            numbered.get_or_insert(t);
        } else if partial.is_none()
            && !peers.iter().any(|&i| branch(model, i, a, t) == Some(Branch::Full))
        {
            partial = Some(t);
        }
    }
    numbered.or(partial)
}

/// A layer stack uses its longest clip's clock and borrows the winning
/// track for each emitter. A single clip needs no table.
#[derive(Clone, Copy)]
struct Frame<'a> {
    clock: Option<&'a Animation>,
    time: f32,
    tracks: &'a [Option<&'a AnimNode>],
}

impl<'a> Frame<'a> {
    fn new(clock: Option<&'a Animation>, time: f32) -> Self {
        Self { clock, time: clock.map_or(time, |a| crate::anim::time_in(a, time)), tracks: &[] }
    }

    fn at(self, model: &Model, i: usize, e: &EmitterSim) -> Option<(&'a AnimNode, f32)> {
        let track = match self.tracks.get(i) {
            Some(t) => *t,
            None => anim_node(model, e, self.clock?),
        };
        Some((track?, self.time))
    }
}

/// A parameter now: keyed by the animation's node (`anim`, and the time
/// in it), else its rest value, else `default`.
fn param(e: &EmitterSim, anim: Option<(&AnimNode, f32)>, which: P, default: f32) -> f32 {
    param_opt(e, anim, which).unwrap_or(default)
}

/// [`param`], `None` where neither the animation nor the model has it (or
/// the animation's key has no value).
fn param_opt(e: &EmitterSim, anim: Option<(&AnimNode, f32)>, which: P) -> Option<f32> {
    if let Some((an, t)) = anim
        && let Some(c) = an.controllers.iter().find(|c| c.name == NAMES[which as usize])
    {
        return sample_one(c, t);
    }
    e.rest[which as usize]
}

/// The emitter's start (`end` false) or end color now, else `default`.
fn color(e: &EmitterSim, anim: Option<(&AnimNode, f32)>, end: bool, default: Vec3) -> Vec3 {
    let name = if end { "colorend" } else { "colorstart" };
    if let Some((an, t)) = anim
        && let Some(c) = an.controllers.iter().find(|c| c.name == name)
    {
        let mut buf = [0.0; 4];
        let len = sample_into(c, t, &mut buf);
        return color3(Some(&buf[..len])).unwrap_or(default);
    }
    e.colors[usize::from(end)].unwrap_or(default)
}

fn color3(v: Option<&[f32]>) -> Option<Vec3> {
    match v {
        Some([r, g, b, ..]) => Some(Vec3::new(*r, *g, *b)),
        _ => None,
    }
}

/// The most particles one emitter keeps.
const MAX_PARTICLES: usize = 2000;

/// The seed every simulation made with [`Particles::new`] starts from.
const SEED: u64 = 0x9E37_79B9_7F4A_7C15;

impl Particles {
    /// The particles of `model` (the model every later call is given),
    /// none yet. Every simulation made so draws the same random numbers:
    /// for a picture that is the same each time. Emitters of one model
    /// that stand together are made with [`Particles::new_seeded`].
    pub fn new(model: &Model) -> Particles {
        Particles::with_rng(model, Rng(SEED))
    }

    /// [`Particles::new`], drawing its own random numbers, by `seed`:
    /// where many of one model run side by side (an area's torches, a
    /// row of fountains), each made with its own seed (its object's or
    /// its tile's number) moves by itself. With one seed, each flame of a
    /// row was a copy of the others, moved over. The same seed gives the
    /// same particles each time.
    pub fn new_seeded(model: &Model, seed: u64) -> Particles {
        Particles::with_rng(model, Rng::seeded(seed))
    }

    fn with_rng(model: &Model, rng: Rng) -> Particles {
        fn emitter(n: &mg_mdl::Node) -> Option<&mg_mdl::Emitter> {
            match &n.kind {
                NodeKind::Emitter(em) => Some(em),
                _ => None,
            }
        }
        let mut emitters: Vec<_> = model
            .nodes
            .iter()
            .enumerate()
            .filter_map(|(node, n)| Some((node, n, emitter(n)?)))
            .map(|(node, n, em)| EmitterSim {
                node,
                peers: None,
                target: n
                    .children
                    .iter()
                    .copied()
                    .find(|&c| matches!(model.nodes[c].kind, NodeKind::Reference(_))),
                update: Update::of(&em.update),
                render: Render::of(&em.render),
                blend: blend_of(&em.blend),
                chunk: em.chunk.as_ref().map(|c| c.to_ascii_lowercase()),
                rest: NAMES.map(|name| n.value(name).and_then(|v| v.first().copied())),
                colors: ["colorstart", "colorend"].map(|name| color3(n.value(name))),
                last_world: None,
                last_node: None,
                particles: Vec::new(),
                owed: 0.0,
                last_time: None,
                last_pos: None,
                bolt: Vec::new(),
                bolt_age: 0.0,
            })
            .collect();
        group_emitters(model, &mut emitters);
        Particles {
            emitters,
            rng,
            restarted: None,
            last_step: LastStep::Ordinary,
            group: None,
            ground: 0.0,
            stopped: false,
        }
    }

    /// Makes no more particles from now on: those there live out their
    /// lives (a looping Single emitter's, which never dies, goes now, and
    /// so does a bolt), as the client lets a fired effect's particles
    /// finish after its model is gone.
    pub fn stop(&mut self) {
        self.stopped = true;
        self.restarted = None;
        for e in &mut self.emitters {
            e.particles.retain(|q| q.life >= 0.0);
            e.bolt.clear();
        }
    }

    /// Whether it was stopped ([`Particles::stop`]).
    pub fn stopped(&self) -> bool {
        self.stopped
    }

    /// Clears particles and lightning after an update, leaving thrown models
    /// alone. Trails and detonations resume from the position and animation
    /// time just sampled.
    pub fn clear_non_chunk_particles(&mut self) {
        // Lightning draws a bolt even if the model names a chunk.
        let sprite = |e: &EmitterSim| e.chunk.is_none() || e.update == Update::Lightning;
        if !self.stopped && self.restarted.is_none() && self.emitters.iter().any(|e| !sprite(e)) {
            let original: Vec<_> = self
                .emitters
                .iter()
                .enumerate()
                .filter(|(_, e)| sprite(e))
                .map(|(i, e)| (i, e.clone()))
                .collect();
            if !original.is_empty() {
                // Cloning the stream would send dust along the stones' paths.
                self.restarted =
                    Some(Box::new(RestartedSprites { original, rng: Rng::seeded(self.rng.0) }));
            }
        }
        for e in self.emitters.iter_mut().filter(|e| sprite(e)) {
            e.particles.clear();
            e.owed = 0.0;
            e.bolt.clear();
            e.bolt_age = 0.0;
        }
    }

    pub fn is_empty(&self) -> bool {
        self.emitters.is_empty()
    }

    /// How many particles are alive, over all the emitters.
    pub fn count(&self) -> usize {
        self.emitters.iter().map(|e| e.particles.len()).sum()
    }

    /// Whether anything is showing (particles or a bolt).
    pub fn live(&self) -> bool {
        self.emitters.iter().any(|e| !e.particles.is_empty() || !e.bolt.is_empty())
    }

    /// Advances by `dt` seconds; `time` is the animation's time (for keyed
    /// parameters and detonations), `pose` the model-space node transforms
    /// and `transform` the instance's.
    pub fn update(
        &mut self,
        model: &Model,
        anim: Option<&Animation>,
        time: f32,
        dt: f32,
        pose: &[Mat4],
        transform: Mat4,
    ) {
        self.update_with_beam(model, anim, time, dt, pose, transform, None);
    }

    /// Number of the last [`Self::update_sampled`] since an ordinary update.
    /// Reading a simulation for another camera leaves its cursor alone.
    pub fn last_sample(&self) -> Option<u64> {
        match &self.last_step {
            LastStep::Sample(s) => Some(s.number),
            _ => None,
        }
    }

    /// Animation name and time supplied at [`Self::last_sample`]. For a
    /// paused simulation, draw with the pose and emitter keys from here
    /// and the current placement of the model.
    pub fn last_sample_playback(&self) -> Option<(Option<&str>, f32)> {
        match &self.last_step {
            LastStep::Sample(s) => Some((s.animation.as_deref(), s.time)),
            _ => None,
        }
    }

    /// As [`Self::update`], remembering which sample of an external clock
    /// this simulation reached. The caller selects the samples to advance.
    /// Use [`Self::last_sample_playback`] to pose the model for another
    /// camera without advancing it.
    #[allow(clippy::too_many_arguments)]
    pub fn update_sampled(
        &mut self,
        model: &Model,
        anim: Option<&Animation>,
        time: f32,
        dt: f32,
        pose: &[Mat4],
        transform: Mat4,
        number: u64,
    ) {
        let mut sample = match std::mem::replace(&mut self.last_step, LastStep::Ordinary) {
            LastStep::Sample(s) => s,
            _ => Box::<Sample>::default(),
        };
        let name = anim.map(|a| a.name.as_str());
        if sample.animation.as_deref() != name {
            sample.animation = name.map(str::to_owned);
        }
        sample.number = number;
        sample.time = time;
        self.update(model, anim, time, dt, pose, transform);
        self.last_step = LastStep::Sample(sample);
    }

    /// As [`Self::update`], with optional world-space endpoints for a beam.
    /// Lightning follows both points between strikes. Point-to-point
    /// particles start at their own emitter and aim at the second point,
    /// keeping their usual motion and travel time.
    #[allow(clippy::too_many_arguments)]
    pub fn update_with_beam(
        &mut self,
        model: &Model,
        anim: Option<&Animation>,
        time: f32,
        dt: f32,
        pose: &[Mat4],
        transform: Mat4,
        beam: Option<[Vec3; 2]>,
    ) {
        self.advance(model, Frame::new(anim, time), dt, pose, transform, beam, None);
    }

    /// As [`Self::update`], with the step number, signed animation seconds
    /// traveled, and an inclusive starting time on the first step of a play.
    /// Pass the result of `mg_preview::play::Player::loop_step` unchanged.
    /// Only detonations follow that clock. Particles still age by `dt`.
    #[allow(clippy::too_many_arguments)]
    pub fn update_looping(
        &mut self,
        model: &Model,
        anim: Option<&Animation>,
        time: f32,
        dt: f32,
        pose: &[Mat4],
        transform: Mat4,
        step: (u64, f32, Option<f32>),
    ) {
        self.advance(model, Frame::new(anim, time), dt, pose, transform, None, Some(step));
    }

    /// Advance and draw a model with layered animations, as for a tile.
    /// Later layers take precedence for the emitters they key. All the
    /// steps (including any warm-up) sample the same pose and time.
    #[allow(clippy::too_many_arguments)]
    pub fn step_layers<'a>(
        &mut self,
        model: &Model,
        layers: impl DoubleEndedIterator<Item = &'a Animation> + Clone,
        time: f32,
        steps: impl IntoIterator<Item = f32>,
        pose: &[Mat4],
        transform: Mat4,
        view: Mat4,
    ) -> (Vec<ParticleBatch>, Vec<Chunk>) {
        let clock = layers.clone().max_by(|a, b| a.length.total_cmp(&b.length));
        let mut frame = Frame::new(clock, time);
        let tracks: Vec<_>;
        if clock.is_some() {
            tracks = self
                .emitters
                .iter()
                .map(|e| layers.clone().rev().find_map(|a| anim_node(model, e, a)))
                .collect();
            frame.tracks = &tracks;
        }
        for dt in steps {
            self.advance(model, frame, dt, pose, transform, None, None);
        }
        (
            self.batches_at(model, frame, pose, transform, view),
            self.chunks_at(model, frame, pose, transform),
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn advance(
        &mut self,
        model: &Model,
        frame: Frame<'_>,
        dt: f32,
        pose: &[Mat4],
        transform: Mat4,
        beam: Option<[Vec3; 2]>,
        step: Option<(u64, f32, Option<f32>)>,
    ) {
        let (loop_travel, start) = match step {
            Some((n, _, _)) if matches!(self.last_step, LastStep::Loop(last) if last == n) => {
                (Some(0.0), None)
            }
            Some((_, seconds, start)) => (Some(seconds), start),
            None => (None, None),
        };
        self.last_step = step.map_or(LastStep::Ordinary, |(n, ..)| LastStep::Loop(n));
        let start = start.zip(frame.clock).map(|(t, a)| crate::anim::time_in(a, t));
        let dt = dt.clamp(0.0, 0.25);
        let t = frame.time;
        let (ground, stopped) = (self.ground, self.stopped);
        let advance = |i: usize, e: &mut EmitterSim, rng: &mut Rng| {
            let node = &model.nodes[e.node];
            let NodeKind::Emitter(em) = &node.kind else { return };
            let at = frame.at(model, i, e);
            let (rest, update) = (e.rest, e.update);
            let p = |which: P, default: f32| -> f32 {
                if let Some((an, t)) = at
                    && let Some(c) = an.controllers.iter().find(|c| c.name == NAMES[which as usize])
                {
                    return sample_one(c, t).unwrap_or(default);
                }
                rest[which as usize].unwrap_or(default)
            };
            let node_pose = pose.get(e.node).copied().unwrap_or(Mat4::IDENTITY);
            let world = transform * node_pose;
            let inherit = em.flags & (0x40 | 0x100) != 0;
            // (`inherit_local`'s, kept in the emitter's space, stay where
            // they are in the model as its animation moves the emitter:
            // moved back by as much. `inherit`'s go with it. A still
            // emitter's are left as they are.)
            let local = em.flags & 0x100 != 0 && em.flags & 0x40 == 0;
            // (A place scaled to nothing, a scale key of 0, has no
            // inverse: particles are not moved by it, and the last place
            // that has one stays the last, the space they are kept in.)
            let node_inverse = inverse_of(node_pose);
            if let Some(inverse) = node_inverse {
                if local && let Some(last) = e.last_node.filter(|last| *last != node_pose) {
                    let back = inverse * last;
                    // (A looping Single emitter's particle stays at it.)
                    for q in e.particles.iter_mut().filter(|q| q.life >= 0.0) {
                        q.pos = back.transform_point3(q.pos);
                        q.origin = back.transform_point3(q.origin);
                        q.vel = back.transform_vector3(q.vel);
                    }
                }
                e.last_node = Some(node_pose);
            }
            let world_inverse = inverse_of(world);
            let space = world_inverse.or_else(|| e.last_world.and_then(inverse_of));
            // (A looping Single emitter's particle never dies: it goes
            // with its emitter where that moved, an object dragged or
            // turned in the area; it stayed where it was born until the
            // area was read again.)
            if world_inverse.is_some() {
                if let Some(last) = e.last_world.filter(|last| !inherit && *last != world)
                    && let Some(last_inverse) = inverse_of(last)
                {
                    let moved = world * last_inverse;
                    for q in e.particles.iter_mut().filter(|q| q.life < 0.0) {
                        q.pos = moved.transform_point3(q.pos);
                        q.origin = moved.transform_point3(q.origin);
                        q.vel = moved.transform_vector3(q.vel);
                    }
                }
                e.last_world = Some(world);
            }
            let bounce = (em.flags & 0x10 != 0 && !inherit).then(|| p(P::BounceCo, 0.0));
            let life = p(P::LifeExp, 1.0);
            // (Down is the world's: particles kept in the emitter's own
            // space fall its way, not along the emitter's axis. A waterfall's
            // emitter points down the fall, and its water rose.)
            let down = Vec3::new(0.0, 0.0, -9.8 * p(P::Mass, 0.0));
            let space = space.unwrap_or(Mat4::IDENTITY);
            let gravity = if inherit { space.transform_vector3(down) } else { down };
            let target_world = e.target.map(|t| {
                transform.transform_point3(pose.get(t).map_or(Vec3::ZERO, |m| m.w_axis.truncate()))
            });
            let here = world.w_axis.truncate();

            // Lightning: a new bolt now and then.
            if update == Update::Lightning {
                if stopped {
                    e.bolt.clear();
                    return;
                }
                e.bolt_age += dt;
                let delay = p(P::LightningDelay, 0.0).max(0.0);
                let ends = beam.or_else(|| target_world.map(|end| [here, end]));
                if let Some([start, target]) = ends
                    && (e.bolt.is_empty() || e.bolt_age >= delay)
                {
                    e.bolt_age = 0.0;
                    let radius =
                        if beam.is_some() { 0.0 } else { p(P::LightningRadius, 0.0).max(0.0) };
                    let end = target
                        + Vec3::new(
                            rng.range(-1.0, 1.0),
                            rng.range(-1.0, 1.0),
                            rng.range(-1.0, 1.0),
                        ) * radius;
                    let subdiv = param_opt(e, at, P::LightningSubdiv)
                        .unwrap_or_else(|| p(P::Birthrate, 0.0))
                        .clamp(0.0, 9.0) as u32;
                    let scale = p(P::LightningScale, 0.0).max(0.0);
                    let mut bolt = vec![start, end];
                    for _ in 0..subdiv.max(1) {
                        let mut next = Vec::with_capacity(bolt.len() * 2);
                        for w in bolt.windows(2) {
                            let (a, b) = (w[0], w[1]);
                            let len = a.distance(b);
                            let jitter = Vec3::new(
                                rng.range(-1.0, 1.0),
                                rng.range(-1.0, 1.0),
                                rng.range(-1.0, 1.0),
                            ) * (scale * len * 0.2);
                            next.push(a);
                            next.push((a + b) * 0.5 + jitter);
                        }
                        next.push(*bolt.last().expect("two points"));
                        bolt = next;
                    }
                    e.bolt = bolt;
                } else if let Some([start, end]) = beam {
                    // Each subdivision halves the interval. Distribute the
                    // motion over it without rerolling the bolt's jitter.
                    let last = e.bolt.len() - 1;
                    let (a, b) = (start - e.bolt[0], end - e.bolt[last]);
                    for (i, p) in e.bolt.iter_mut().enumerate().take(last).skip(1) {
                        *p += a.lerp(b, i as f32 / last as f32);
                    }
                    e.bolt[0] = start;
                    e.bolt[last] = end;
                }
                e.last_time = Some(t);
                return;
            }

            // Aim at the beam target or the model's reference child.
            // Both are in world space before a kept particle's conversion.
            let target_world = beam.map(|[_, end]| end).or(target_world);
            let p2p = em.flags & 0x1 != 0 && target_world.is_some();
            let bezier_path = em.flags & 0x2 != 0;
            let to_space = |w: Vec3| if inherit { space.transform_point3(w) } else { w };
            let target = target_world.map(to_space);
            let z_axis = if inherit {
                Vec3::Z
            } else {
                world.transform_vector3(Vec3::Z).normalize_or(Vec3::Z)
            };
            let (src, trg) = (p(P::Bezier2, 0.0), p(P::Bezier3, 0.0));
            let combine = p(P::CombineTime, 0.0);
            let travel = if combine > 0.0 { combine } else { life };
            let (grav, drag, threshold) = (p(P::Grav, 0.0), p(P::Drag, 1.0), p(P::Threshold, 0.0));

            // Age and move.
            e.particles.retain_mut(|q| {
                q.age += dt;
                match target {
                    Some(tg) if p2p && bezier_path => {
                        let u = (q.age / travel.max(1e-3)).clamp(0.0, 1.0);
                        q.pos = bezier(q.origin, q.origin + z_axis * src, tg + z_axis * trg, tg, u);
                    }
                    Some(tg) if p2p => {
                        let to = tg - q.pos;
                        let dist = to.length();
                        if threshold > 0.0 && dist < threshold {
                            return false;
                        }
                        q.vel = q.vel * drag.clamp(0.0, 1.0).powf(dt)
                            + to.normalize_or_zero() * grav * dt;
                        q.pos += q.vel * dt;
                    }
                    _ => {
                        q.vel += gravity * dt;
                        q.pos += q.vel * dt;
                        if let Some(co) = bounce
                            && q.pos.z < ground
                            && q.vel.z < 0.0
                        {
                            q.pos.z = ground;
                            q.vel = Vec3::new(q.vel.x, q.vel.y, -q.vel.z * co) * BOUNCE_KEEP;
                        }
                    }
                }
                q.life < 0.0 || q.age < q.life
            });
            // Spawn.
            let moved = e.last_pos.map_or(0.0, |last| last.distance(here));
            e.last_pos = Some(here);
            let trail = em.spawntype == 1;
            let count = match update {
                _ if stopped => 0,
                Update::Single => usize::from(e.particles.is_empty()),
                Update::Explosion => {
                    // A detonate key between the last time and now.
                    let keys =
                        at.and_then(|(an, _)| an.controllers.iter().find(|c| c.name == "detonate"));
                    // On a new play the previous sample belongs to an
                    // unrelated interval. Include the new starting key once.
                    let fired = match (keys, start.or(e.last_time), frame.clock) {
                        (Some(c), Some(last), Some(a)) => c.times.iter().any(|&k| {
                            start == Some(k) || crossed(last, t, k, loop_travel, a.length)
                        }),
                        _ => false,
                    };
                    if fired { p(P::Birthrate, 0.0).max(0.0) as usize } else { 0 }
                }
                Update::Fountain => {
                    // (A birthrate under 1 a second makes none: the client
                    // drew no particle of 0.5 or 0.667 in ten seconds,
                    // ASCII or compiled, and 1.5 a second of 1.5;
                    // `reading_particle_turn_and_birth`. None of the
                    // game's 9,530 emitters has such a birthrate.)
                    let rate = p(P::Birthrate, 0.0);
                    let rate = if !trail && rate < 1.0 { 0.0 } else { rate.max(0.0) };
                    e.owed += rate * if trail { moved } else { dt };
                    let n = e.owed.floor();
                    e.owed -= n;
                    n as usize
                }
                _ => 0,
            };
            e.last_time = Some(t);
            let (xs, ys) = (p(P::XSize, 0.0) / 100.0, p(P::YSize, 0.0) / 100.0);
            let spread = p(P::Spread, 0.0);
            let (v0, rv) = (p(P::Velocity, 0.0), p(P::RandVel, 0.0));
            for _ in 0..count.min(MAX_PARTICLES.saturating_sub(e.particles.len())) {
                let local = Vec3::new(rng.range(-0.5, 0.5) * xs, rng.range(-0.5, 0.5) * ys, 0.0);
                // A direction within the cone around +Z.
                let theta = rng.range(0.0, spread * 0.5);
                let phi = rng.range(0.0, std::f32::consts::TAU);
                let dir = Vec3::new(theta.sin() * phi.cos(), theta.sin() * phi.sin(), theta.cos());
                let speed = v0 + rng.range(0.0, rv);
                let (pos, vel) = if inherit {
                    (local, dir * speed)
                } else {
                    (
                        world.transform_point3(local),
                        world.transform_vector3(dir).normalize_or_zero() * speed,
                    )
                };
                let frame0 = if em.flags & 0x20 != 0 { rng.range(0.0, 64.0) } else { 0.0 };
                e.particles.push(Particle {
                    pos,
                    origin: pos,
                    vel: if update == Update::Single { Vec3::ZERO } else { vel },
                    age: 0.0,
                    life: if update == Update::Single && em.looping { -1.0 } else { life },
                    frame0,
                });
            }
        };
        if let Some(sprites) = &mut self.restarted {
            let mut original = sprites.original.iter_mut().peekable();
            for (i, e) in self.emitters.iter_mut().enumerate() {
                if let Some((_, old)) = original.next_if(|(index, _)| *index == i) {
                    advance(i, old, &mut self.rng);
                    advance(i, e, &mut sprites.rng);
                } else {
                    advance(i, e, &mut self.rng);
                }
            }
        } else {
            for (i, e) in self.emitters.iter_mut().enumerate() {
                advance(i, e, &mut self.rng);
            }
        }
    }

    /// The particles as camera-facing (or aligned) quads, for a camera with
    /// this view matrix.
    pub fn batches(
        &self,
        model: &Model,
        anim: Option<&Animation>,
        time: f32,
        pose: &[Mat4],
        transform: Mat4,
        view: Mat4,
    ) -> Vec<ParticleBatch> {
        self.batches_at(model, Frame::new(anim, time), pose, transform, view)
    }

    fn batches_at(
        &self,
        model: &Model,
        frame: Frame<'_>,
        pose: &[Mat4],
        transform: Mat4,
        view: Mat4,
    ) -> Vec<ParticleBatch> {
        let inv_view = view.inverse();
        let eye = inv_view.w_axis.truncate();
        let (cam_right, cam_up) = (inv_view.x_axis.truncate(), inv_view.y_axis.truncate());
        let mut out = Vec::new();
        for (i, e) in self.emitters.iter().enumerate() {
            let node = &model.nodes[e.node];
            let NodeKind::Emitter(em) = &node.kind else { continue };
            if e.bolt.len() >= 2 {
                let at = frame.at(model, i, e);
                let p = |which, default| param(e, at, which, default);
                let size = p(P::SizeStart, 0.0);
                let width = if size > 0.0 { size } else { 0.1 };
                let c = color(e, at, false, Vec3::ONE);
                let color = [c.x, c.y, c.z, p(P::AlphaStart, 1.0)];
                let points: Vec<(Vec3, f32, [f32; 4])> =
                    e.bolt.iter().map(|&q| (q, width, color)).collect();
                out.push(ParticleBatch {
                    texture: em.texture.clone(),
                    blend: e.blend,
                    render_order: em.render_order,
                    vertices: strip(&points, None, eye),
                    tint: None,
                    // (Soft as other particles, by its size: the client
                    // gave a bolt of size 0.5 a softness of 20;
                    // `reading_soft_particles_of_lightning_and_linked`.)
                    softness: soft(size, p(P::SizeEnd, 0.0), e.render),
                });
                continue;
            }
            if e.particles.is_empty() || em.chunk.is_some() {
                continue;
            }
            let at = frame.at(model, i, e);
            let p = |which, default| param(e, at, which, default);
            let (s0, s1) = (p(P::SizeStart, 1.0), p(P::SizeEnd, 1.0));
            let softness = soft(s0, s1, e.render);
            let world = transform * pose.get(e.node).copied().unwrap_or(Mat4::IDENTITY);
            let grown = grown_by(world);
            let (s0, s1) = (s0 * grown, s1 * grown);
            let tint = (em.flags & 0x8 != 0).then(|| world.w_axis.truncate());
            let inherit = em.flags & (0x40 | 0x100) != 0;
            let (c0, c1) = (color(e, at, false, Vec3::ONE), color(e, at, true, Vec3::ONE));
            let (a0, a1) = (p(P::AlphaStart, 1.0), p(P::AlphaEnd, 1.0));
            let (sy0, sy1) = (p(P::SizeStartY, 0.0) * grown, p(P::SizeEndY, 0.0) * grown);
            // (Radians a second: the client turned a 0.25 particle a
            // quarter turn in about 7 s; `reading_particle_spin_and_order`.)
            let rot_speed = p(P::ParticleRot, 0.0);
            // (Absent, 10, as compilers write it; every one of the game's
            // 332 motion-blurred emitters has its own. Not read in the
            // client: a hand-written ASCII model without one.)
            let blur = p(P::BlurLength, 10.0);
            let (fps, f0, f1) = (p(P::Fps, 0.0), p(P::FrameStart, 0.0), p(P::FrameEnd, 0.0));
            let (gx, gy) = (em.xgrid.max(1), em.ygrid.max(1));
            let frames = (f1 - f0 + 1.0).max(1.0);
            let render = e.render;
            if render == Render::Linked {
                // One strip through the particles, oldest first.
                let mut order: Vec<&Particle> = e.particles.iter().collect();
                order.sort_by(|a, b| b.age.total_cmp(&a.age));
                let points: Vec<(Vec3, f32, [f32; 4])> = order
                    .iter()
                    .map(|q| {
                        let k = if q.life > 0.0 { (q.age / q.life).clamp(0.0, 1.0) } else { 0.0 };
                        let pos = if inherit { world.transform_point3(q.pos) } else { q.pos };
                        let c = c0.lerp(c1, k);
                        // (A ribbon is twice its particles' size across:
                        // their size to either side. Seen in the client.)
                        (pos, 2.0 * (s0 + (s1 - s0) * k), [c.x, c.y, c.z, a0 + (a1 - a0) * k])
                    })
                    .collect();
                // Each particle's frame of the flip-book, as a quad's.
                let cells: Vec<(Vec2, Vec2)> = order
                    .iter()
                    .map(|q| {
                        let frame =
                            (f0 + (q.frame0 + q.age * fps).floor() % frames).min(f1.max(f0)) as u32;
                        cell(frame, gx, gy)
                    })
                    .collect();
                out.push(ParticleBatch {
                    texture: em.texture.clone(),
                    blend: e.blend,
                    render_order: em.render_order,
                    vertices: strip(&points, Some(&cells), eye),
                    tint,
                    softness,
                });
                continue;
            }
            // (Six vertices a particle, in the order they were born, the
            // newest over the older, as the client draws them, whichever
            // is nearer the eye: a rising and a falling column alike;
            // `reading_particle_spin_and_order`.)
            let mut vertices: Vec<ParticleVertex> = Vec::with_capacity(e.particles.len() * 6);
            for q in &e.particles {
                let k = if q.life > 0.0 { (q.age / q.life).clamp(0.0, 1.0) } else { 0.0 };
                let pos = if inherit { world.transform_point3(q.pos) } else { q.pos };
                let color = c0.lerp(c1, k);
                let alpha = a0 + (a1 - a0) * k;
                let sx = s0 + (s1 - s0) * k;
                let sy = if sy0 > 0.0 || sy1 > 0.0 { sy0 + (sy1 - sy0) * k } else { sx };
                let frame = (f0 + (q.frame0 + q.age * fps).floor() % frames).min(f1.max(f0)) as u32;
                let (uv0, uv1) = cell(frame, gx, gy);
                // (Upright where it doesn't spin: the client draws a still
                // emitter's square particles square, each of them, not each
                // turned by a random angle; `surfaces_in_the_client`. A
                // spinning one starts upright too, turning anticlockwise as
                // seen: `reading_particle_spin_and_order`.)
                let angle = rot_speed * q.age;
                if render == Render::MotionBlur {
                    let quad = motion_blur(
                        q,
                        inherit,
                        world,
                        eye,
                        (sx, sy),
                        blur,
                        (uv0, uv1),
                        color,
                        alpha,
                    );
                    vertices.extend(quad.into_iter().flatten());
                    continue;
                }
                let (right, up) = match render {
                    // Upright, turned about the world's Z to the eye (a
                    // shaft of light); `billboard_to_world_z` lies flat,
                    // facing up (the glow at the shaft's foot). Seen in
                    // the client: `particles_look`, `MG_PARTICLES=worldz`;
                    // turned to the eye from every side, however the
                    // emitter is turned: `upright_particles_look`.
                    Render::AlignedToWorldZ => {
                        let to_eye = (eye - pos) * Vec3::new(1.0, 1.0, 0.0);
                        let r = Vec3::Z.cross(to_eye).normalize_or(Vec3::X);
                        (r, Vec3::Z)
                    }
                    // Lie flat in the emitter's local XY plane, facing
                    // along the emitter's Z axis. This matches the game;
                    // seen from behind, the client draws nothing of it
                    // unless the emitter is two-sided (`twosidedtex`):
                    // `local_z_particles_lie_as_the_client_lays_them`.
                    Render::BillboardToLocalZ => {
                        let r = world.transform_vector3(Vec3::X).normalize_or(Vec3::X);
                        let u = world.transform_vector3(Vec3::Y).normalize_or(Vec3::Y);
                        if !em.two_sided && r.cross(u).dot(eye - pos) <= 0.0 {
                            continue;
                        }
                        (r, u)
                    }
                    // The front faces world +Z, however the emitter is
                    // turned (`particles_look`, `MG_PARTICLES=worldz-sides`).
                    Render::BillboardToWorldZ => {
                        if !em.two_sided && eye.z <= pos.z {
                            continue;
                        }
                        (Vec3::X, Vec3::Y)
                    }
                    Render::AlignedToParticleDir => {
                        let world_vel =
                            if inherit { world.transform_vector3(q.vel) } else { q.vel };
                        let d = world_vel.normalize_or(Vec3::Z);
                        let r = d.cross(eye - pos).normalize_or(Vec3::X);
                        (r, d)
                    }
                    Render::Normal | Render::Linked | Render::MotionBlur => {
                        let rot = Quat::from_axis_angle((eye - pos).normalize_or(Vec3::Z), angle);
                        (rot * cam_right, rot * cam_up)
                    }
                };
                let (hx, hy) = (right * sx * 0.5, up * sy * 0.5);
                let c = [color.x, color.y, color.z, alpha];
                let v = |p: Vec3, uv: Vec2| ParticleVertex {
                    pos: p.to_array(),
                    uv: uv.to_array(),
                    color: c,
                    softness: 0.0,
                };
                let (bl, br, tr, tl) = (pos - hx - hy, pos + hx - hy, pos + hx + hy, pos - hx + hy);
                vertices.extend([
                    v(bl, Vec2::new(uv0.x, uv0.y)),
                    v(br, Vec2::new(uv1.x, uv0.y)),
                    v(tr, Vec2::new(uv1.x, uv1.y)),
                    v(bl, Vec2::new(uv0.x, uv0.y)),
                    v(tr, Vec2::new(uv1.x, uv1.y)),
                    v(tl, Vec2::new(uv0.x, uv1.y)),
                ]);
            }
            out.push(ParticleBatch {
                texture: em.texture.clone(),
                blend: e.blend,
                render_order: em.render_order,
                vertices,
                tint,
                softness,
            });
        }
        out
    }

    /// Chunk emitters' particles: their models where they are, tumbling.
    pub fn chunks(
        &self,
        model: &Model,
        anim: Option<&Animation>,
        time: f32,
        pose: &[Mat4],
        transform: Mat4,
    ) -> Vec<Chunk> {
        self.chunks_at(model, Frame::new(anim, time), pose, transform)
    }

    fn chunks_at(
        &self,
        model: &Model,
        frame: Frame<'_>,
        pose: &[Mat4],
        transform: Mat4,
    ) -> Vec<Chunk> {
        let mut out = Vec::new();
        for (i, e) in self.emitters.iter().enumerate() {
            if e.particles.is_empty() {
                continue;
            }
            let NodeKind::Emitter(em) = &model.nodes[e.node].kind else { continue };
            let Some(chunk) = &e.chunk else { continue };
            let at = frame.at(model, i, e);
            let p = |which, default| param(e, at, which, default);
            let world = transform * pose.get(e.node).copied().unwrap_or(Mat4::IDENTITY);
            let inherit = em.flags & (0x40 | 0x100) != 0;
            // (At the model's own size: the client draws chunks of sizes
            // 0.25, 0.5 and 1 alike, `reading_chunk_size`. As much bigger
            // as the emitter is scaled where it stands, as its quads are:
            // not read for chunks.)
            let grown = grown_by(world);
            // (Radians a second about the emitter's z, from the way the
            // emitter faces at birth, anticlockwise seen from above: as the
            // quads' spin, read in the client, `reading_chunk_spin`. It
            // was taken as turns a second about an axis of each chunk's
            // own, from a random angle.)
            let spin = p(P::ParticleRot, 0.0);
            let facing = rotation_of(world);
            for q in &e.particles {
                let pos = if inherit { world.transform_point3(q.pos) } else { q.pos };
                let rot = facing * Quat::from_rotation_z(spin * q.age);
                out.push(Chunk {
                    model: chunk.clone(),
                    transform: Mat4::from_scale_rotation_translation(Vec3::splat(grown), rot, pos),
                });
            }
        }
        out
    }
}

/// How `world` turns, its scale taken out (none where it is degenerate).
fn rotation_of(world: Mat4) -> Quat {
    let (x, y, z) = (world.x_axis.truncate(), world.y_axis.truncate(), world.z_axis.truncate());
    let (lx, ly, lz) = (x.length(), y.length(), z.length());
    if !(lx > 1e-6 && ly > 1e-6 && lz > 1e-6 && lx.is_finite() && ly.is_finite() && lz.is_finite())
    {
        return Quat::IDENTITY;
    }
    let mut basis = glam::Mat3::from_cols(x / lx, y / ly, z / lz);
    if basis.determinant() < 0.0 {
        basis.x_axis = -basis.x_axis;
    }
    let q = Quat::from_mat3(&basis);
    if q.is_finite() { q.normalize() } else { Quat::IDENTITY }
}

/// How much bigger an emitter's particles are drawn than their sizes
/// say: as much as its node is scaled where it stands (`world`, through a
/// placed object's visual transform, a creature's `WING_TAIL_SCALE` for
/// its tail and wings, their own visual transform). Their speed is not:
/// read in the client, `client_render/part_emitters.rs` (a tail scaled 3
/// threw squares three times as big, rising as far in their life).
fn grown_by(world: Mat4) -> f32 {
    world.x_axis.truncate().length()
}

/// A `Motion_Blur` particle's quad: twice its size across and from its
/// head back to where its tail has got to, faded out there, as the client
/// draws one (`client_render.rs`'s `reading_motion_blur_*`, 2026-10-30):
/// the tail follows the particle `0.76 × blurlength` seconds behind, so
/// that a streak is `speed × τ × (1 − e^(−age/τ))` longer than the square
/// (a 2 m/s particle's 1.3 m at its 0.9th second with `blurlength` 1, 0.56
/// m with 0.25). None with `blurlength` 0, as the client draws none.
#[allow(clippy::too_many_arguments)]
fn motion_blur(
    q: &Particle,
    inherit: bool,
    world: Mat4,
    eye: Vec3,
    (sx, sy): (f32, f32),
    blur: f32,
    (uv0, uv1): (Vec2, Vec2),
    color: Vec3,
    alpha: f32,
) -> Option<[ParticleVertex; 6]> {
    if blur <= 0.0 {
        return None;
    }
    let pos = if inherit { world.transform_point3(q.pos) } else { q.pos };
    let vel = if inherit { world.transform_vector3(q.vel) } else { q.vel };
    let d = vel.normalize_or(Vec3::Z);
    let r = d.cross(eye - pos).normalize_or(Vec3::X) * sx;
    let tau = BLUR_SECONDS * blur;
    let trail = vel.length() * tau * (1.0 - (-q.age / tau).exp());
    let (head, tail) = (pos + d * sy, pos - d * (sy + trail));
    let v = |p: Vec3, uv: Vec2, a: f32| ParticleVertex {
        pos: p.to_array(),
        uv: uv.to_array(),
        color: [color.x, color.y, color.z, a],
        softness: 0.0,
    };
    let (bl, br) = (v(tail - r, uv0, 0.0), v(tail + r, Vec2::new(uv1.x, uv0.y), 0.0));
    let (tr, tl) = (v(head + r, uv1, alpha), v(head - r, Vec2::new(uv0.x, uv1.y), alpha));
    Some([bl, br, tr, bl, tr, tl])
}

/// How far behind a `Motion_Blur` particle's tail follows it, seconds a
/// unit of `blurlength` (fitted to the client's streaks: [`motion_blur`]).
const BLUR_SECONDS: f32 = 0.76;

/// A flip-book's frame as the corners of its cell in the texture: the
/// first frame is the picture's top left, and they go along each row and
/// down the rows, as the game plays them. (v is 0 at the picture's bottom:
/// the top row is the last. A fog whose frames go from nothing at the top
/// to thick at the bottom fades in; begun at the bottom, each puff was
/// born at its thickest. Seen in the client: `particles_look`.)
fn cell(frame: u32, gx: u32, gy: u32) -> (Vec2, Vec2) {
    let (fx, fy) = (frame % gx, gy - 1 - frame / gx % gy);
    let uv0 = Vec2::new(fx as f32 / gx as f32, fy as f32 / gy as f32);
    (uv0, uv0 + Vec2::new(1.0 / gx as f32, 1.0 / gy as f32))
}

/// How far along its cell a linked particle's piece is at the next
/// particle, `gap` metres on, for a ribbon `width` across (twice the
/// particle's size): `gap / (gap + size / 2)`, fitted to the client's
/// (`batch6_ribbon_sizes`: 0.93 to 0.63 at a metre's gap for sizes 0.15 to
/// 1.2 m). The cell runs on past the next particle, where the next piece
/// starts its own.
fn reach(gap: f32, width: f32) -> f32 {
    let run = gap + width / 4.0;
    if run > 0.0 { gap / run } else { 1.0 }
}

/// Camera-facing quads joining points (position, width, colour). Without
/// `cells`, the texture's v runs along the whole strip (a bolt of
/// lightning). With them (one a point: the corners of its frame in the
/// texture), each piece is its first point's particle stretched to reach
/// the next, showing that particle's frame: linked particles. (Drawn with
/// the whole texture, a flip-book's frames showed side by side along the
/// strip: a lattice over a ground mist.)
fn strip(
    points: &[(Vec3, f32, [f32; 4])],
    cells: Option<&[(Vec2, Vec2)]>,
    eye: Vec3,
) -> Vec<ParticleVertex> {
    let mut out = Vec::new();
    let n = points.len().saturating_sub(1).max(1) as f32;
    for (i, w) in points.windows(2).enumerate() {
        let ((a, wa, ca), (b, wb, cb)) = (w[0], w[1]);
        let side =
            |p: Vec3, width: f32| (b - a).cross(eye - p).normalize_or(Vec3::X) * (width * 0.5);
        let (sa, sb) = (side(a, wa), side(b, wb));
        let (uv0, uv1) = match cells.and_then(|c| c.get(i)) {
            // (The piece's cell reaches the next particle at
            // `gap / (gap + size / 2)` of it, running on half the older
            // particle's size past it, as the client draws it
            // (`batch6_ribbon_sizes`); the width is twice the size.)
            Some(&(c0, c1)) => {
                (c0, Vec2::new(c1.x, c0.y + (c1.y - c0.y) * reach(a.distance(b), wa)))
            }
            None => (Vec2::new(0.0, i as f32 / n), Vec2::new(1.0, (i + 1) as f32 / n)),
        };
        let v = |p: Vec3, u: f32, v: f32, c: [f32; 4]| ParticleVertex {
            pos: p.to_array(),
            uv: [u, v],
            color: c,
            softness: 0.0,
        };
        out.extend([
            v(a - sa, uv0.x, uv0.y, ca),
            v(a + sa, uv1.x, uv0.y, ca),
            v(b + sb, uv1.x, uv1.y, cb),
            v(a - sa, uv0.x, uv0.y, ca),
            v(b + sb, uv1.x, uv1.y, cb),
            v(b - sb, uv0.x, uv1.y, cb),
        ]);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use mg_mdl::{Controller, Emitter, Node};

    #[test]
    fn detonate_at_either_end_of_a_loop_fires_only_on_arrival() {
        for key in [0.0, 1.0, 1.0001] {
            assert!(crossed(0.125, 0.0, key, Some(-0.125), 1.0));
            assert!(!crossed(0.0, 0.875, key, Some(-0.125), 1.0));
            assert!(crossed(0.875, 0.0, key, Some(0.125), 1.0));
            assert!(!crossed(0.0, 0.125, key, Some(0.125), 1.0));
        }
        // Outside live loops, decreasing time still means a forward wrap.
        assert!(crossed(0.875, 0.125, 1.0, None, 1.0));
        assert!(!crossed(0.875, 0.125, 0.5, None, 1.0));
    }

    /// The client's `particleSoftness` (`soft_particles_in_the_client`):
    /// 10 over the larger size, none for the emitters laid along an axis.
    #[test]
    fn softness_is_the_client_s() {
        for (start, end, render, want) in [
            (0.25, 0.25, "Normal", 40.0),
            (0.5, 0.5, "normal", 20.0),
            (1.0, 1.0, "Normal", 10.0),
            (2.0, 2.0, "Normal", 5.0),
            (1.2, 1.2, "Normal", 10.0 / 1.2),
            (0.25, 1.0, "Normal", 10.0),
            (1.0, 0.25, "Normal", 10.0),
            (0.5, 0.5, "Aligned_to_World_Z", 20.0),
            (0.5, 0.5, "Motion_Blur", 20.0),
            (0.5, 0.5, "Billboard_to_Local_Z", 0.0),
            (0.5, 0.5, "Billboard_to_World_Z", 0.0),
            (0.0, 0.0, "Normal", 0.0),
        ] {
            let got = softness(start, end, render);
            assert!((got - want).abs() < 1e-4, "{start} {end} {render}: {got}");
        }
    }

    fn fountain() -> Model {
        let mut root = Node::new("m", NodeKind::Dummy);
        root.children = vec![1];
        let mut e = Node::new(
            "fire",
            NodeKind::Emitter(Emitter {
                update: "Fountain".into(),
                render: "Normal".into(),
                blend: "Lighten".into(),
                xgrid: 2,
                ygrid: 2,
                ..Default::default()
            }),
        );
        e.parent = Some(0);
        for (name, v) in
            [("birthrate", 10.0), ("lifeexp", 1.0), ("velocity", 1.0), ("sizestart", 0.5)]
        {
            e.controllers.push(Controller::constant(name, &[v]));
        }
        Model { name: "m".into(), nodes: vec![root, e], ..Default::default() }
    }

    fn spray(parent: usize, part: i32, rate: f32, alpha: f32) -> AnimNode {
        AnimNode {
            name: "FIRE".into(),
            parent: Some(parent),
            part: Some(part),
            controllers: vec![
                Controller::constant("birthrate", &[rate]),
                Controller::constant("alphastart", &[alpha]),
            ],
            ..Default::default()
        }
    }

    // Count the particles simulated for each emitter and read the alpha it drew them with.
    fn sprays(m: &Model, a: &Animation) -> Vec<(usize, f32)> {
        let pose = crate::rest_pose(m);
        let mut p = Particles::new(m);
        p.update(m, Some(a), 0.0, 0.1, &pose, Mat4::IDENTITY);
        p.batches(m, Some(a), 0.0, &pose, Mat4::IDENTITY, Mat4::IDENTITY)
            .iter()
            .map(|b| (b.vertices.len() / 6, b.vertices[0].color[3]))
            .collect()
    }

    #[test]
    fn repeated_emitters_by_part() {
        let mut m = fountain();
        m.nodes[0].part = Some(0);
        m.nodes[1].part = Some(8);
        m.nodes.push(m.nodes[1].clone());
        m.nodes[2].part = Some(3);
        m.nodes[0].children.push(2);
        let root = AnimNode { name: "m".into(), part: Some(0), ..Default::default() };
        let mut a = Animation {
            nodes: vec![root, spray(0, 3, 20.0, 0.5), spray(0, 8, 30.0, 0.25)],
            ..Default::default()
        };
        assert_eq!(sprays(&m, &a), [(3, 0.25), (2, 0.5)], "tracks in reverse order");
        a.nodes[2].part = Some(3);
        assert_eq!(sprays(&m, &a), [(2, 0.5), (2, 0.5)], "indistinguishable siblings");
        a.nodes.pop();
        assert_eq!(sprays(&m, &a), [(1, 1.0), (2, 0.5)], "the missing track stays at rest");
        // The same part keyed in two layers still belongs to one emitter.
        let mut p = Particles::new(&m);
        let (batches, _) = p.step_layers(
            &m,
            [&a, &a].into_iter(),
            0.0,
            [0.1],
            &crate::rest_pose(&m),
            Mat4::IDENTITY,
            Mat4::IDENTITY,
        );
        assert_eq!(p.count(), 3);
        assert_eq!(batches[0].vertices[0].color[3], 1.0);
        m.nodes[2].name = "other".into();
        a.nodes.remove(0);
        a.nodes[0].parent = None;
        assert_eq!(sprays(&m, &a), [(2, 0.5), (1, 1.0)], "unique name in a partial clip");
    }

    #[test]
    fn repeated_emitters_in_a_supermodels_clip() {
        let mut m = fountain();
        let mut mount = Node::new("mount", NodeKind::Dummy);
        mount.parent = Some(0);
        mount.children.push(3);
        m.nodes[0].children.push(2);
        m.nodes.push(mount);
        m.nodes.push(m.nodes[1].clone());
        m.nodes[3].parent = Some(2);
        for (i, n) in m.nodes.iter_mut().enumerate() {
            n.part = Some(i as i32);
        }
        let mut a = Animation {
            nodes: vec![
                AnimNode { name: "supermodel".into(), ..Default::default() },
                spray(0, 1, 30.0, 0.25),
                AnimNode { name: "mount".into(), parent: Some(0), ..Default::default() },
                spray(2, 3, 20.0, 0.5),
            ],
            ..Default::default()
        };
        assert_eq!(
            sprays(&m, &a),
            [(3, 0.25), (2, 0.5)],
            "the two models name their roots differently"
        );
        a.nodes[1].part = Some(3);
        assert_eq!(sprays(&m, &a), [(3, 0.25), (2, 0.5)], "the root track reuses the mounted part");
        a.nodes[1].part = Some(1);
        a.nodes.remove(2);
        a.nodes[2].parent = Some(0);
        a.nodes.swap(1, 2);
        assert_eq!(sprays(&m, &a), [(3, 0.25), (2, 0.5)], "the clip omits the mount");
        a.nodes.remove(1);
        a.nodes[1].part = None;
        for n in &mut m.nodes {
            n.part = None;
        }
        assert_eq!(sprays(&m, &a), [(3, 0.25), (1, 1.0)], "only the root's emitter is keyed");
    }

    #[test]
    fn repeated_emitters_by_branch() {
        let mut m = fountain();
        let mut fire = m.nodes.pop().unwrap();
        m.nodes[0].children = vec![1, 4];
        for name in ["Left", "Right"] {
            let i = m.nodes.len();
            let mut side = Node::new(name, NodeKind::Dummy);
            side.parent = Some(0);
            side.children = vec![i + 1];
            let mut mount = Node::new("mount", NodeKind::Dummy);
            mount.parent = Some(i);
            mount.children = vec![i + 2];
            fire.parent = Some(i + 1);
            m.nodes.extend([side, mount, fire.clone()]);
        }
        for (i, n) in m.nodes.iter_mut().enumerate() {
            n.part = Some(i as i32);
        }
        // A compiler can give both tracks the first emitter's part.
        let mut a = Animation::default();
        for i in [0, 4, 5, 6, 1, 2, 3] {
            let n = &m.nodes[i];
            a.nodes.push(match i {
                6 => spray(2, 3, 20.0, 0.5),
                3 => spray(5, 3, 30.0, 0.25),
                _ => AnimNode {
                    name: n.name.to_ascii_uppercase(),
                    parent: n.parent.map(|p| if p == 0 { 0 } else { a.nodes.len() - 1 }),
                    part: n.part,
                    ..Default::default()
                },
            });
        }
        assert_eq!(sprays(&m, &a), [(3, 0.25), (2, 0.5)]);
        let left = a.nodes.pop().unwrap();
        assert_eq!(
            sprays(&m, &a),
            [(1, 1.0), (2, 0.5)],
            "only the right track, with a reused part"
        );
        a.nodes.push(left);
        for n in &mut m.nodes {
            n.part = None;
        }
        for n in &mut a.nodes {
            n.part = None;
        }
        assert_eq!(sprays(&m, &a), [(3, 0.25), (2, 0.5)], "text model");
        a.nodes.pop();
        assert_eq!(sprays(&m, &a), [(1, 1.0), (2, 0.5)], "only the right track");
        let mut right = Animation { nodes: a.nodes[1..4].to_vec(), ..Default::default() };
        for n in &mut right.nodes {
            n.parent = n.parent.and_then(|i| i.checked_sub(1));
        }
        assert_eq!(sprays(&m, &right), [(1, 1.0), (2, 0.5)], "clip rooted at Right");

        // A third emitter hangs directly under Left. Its track precedes
        // the one under Left's mount.
        fire.parent = Some(1);
        let index = m.nodes.len();
        m.nodes[1].children.push(index);
        m.nodes.push(fire);
        a.nodes.insert(5, spray(4, 3, 40.0, 0.125));
        a.nodes.push(spray(6, 3, 30.0, 0.25));
        assert_eq!(sprays(&m, &a), [(3, 0.25), (2, 0.5), (4, 0.125)]);

        // The clip keeps both mounts but reuses the first one's number.
        // Only the direct emitter on the left has a track on that side.
        a.nodes.pop();
        for (i, n) in m.nodes.iter_mut().enumerate() {
            n.part = Some(i as i32);
        }
        for (n, part) in a.nodes.iter_mut().zip([0, 4, 5, 6, 1, 3, 5]) {
            n.part = Some(part);
        }
        assert_eq!(sprays(&m, &a), [(1, 1.0), (2, 0.5), (4, 0.125)]);
    }

    /// A waterfall of Medieval Rural: a heavy fountain turned to point
    /// down, its particles kept in its own space. They fall.
    #[test]
    fn particles_kept_with_a_turned_emitter_fall_the_world_s_way() {
        for (flags, turned) in [(0x40, true), (0x40, false), (0, true), (0, false)] {
            let mut m = fountain();
            let NodeKind::Emitter(em) = &mut m.nodes[1].kind else { unreachable!() };
            em.flags = flags;
            m.nodes[1].controllers.push(Controller::constant("mass", &[1.0]));
            m.nodes[1].controllers.retain(|c| c.name != "velocity");
            m.nodes[1].controllers.push(Controller::constant("velocity", &[0.0]));
            if turned {
                // Upside down, about X.
                m.nodes[1].orientation = [1.0, 0.0, 0.0, 0.0];
            }
            let pose = crate::rest_pose(&m);
            let mut p = Particles::new(&m);
            for _ in 0..10 {
                p.update(&m, None, 0.0, 0.1, &pose, Mat4::IDENTITY);
            }
            let eye = Mat4::look_at_rh(Vec3::new(0.0, -5.0, 1.0), Vec3::ZERO, Vec3::Z);
            let b = p.batches(&m, None, 0.0, &pose, Mat4::IDENTITY, eye);
            let lowest = b[0].vertices.iter().map(|v| v.pos[2]).fold(f32::MAX, f32::min);
            let highest = b[0].vertices.iter().map(|v| v.pos[2]).fold(f32::MIN, f32::max);
            assert!(lowest < -1.0 && highest < 1.0, "{flags:#x} {turned}: {lowest} to {highest}");
        }
    }

    /// An emitter 1 m off a dummy that its animation turns once a second
    /// (the elemental shield's ring): with `inherit_local` or neither
    /// flag its particles stay where they were born in the model, so they
    /// lie all round the circle; with `inherit` (or both) they turn with
    /// the emitter, all in one quarter, as in the client
    /// (`reading_kept_particle_flags`). Kept ones go with the model where
    /// it moves. A still emitter's are left as they were.
    #[test]
    fn particles_stay_in_the_model_as_its_animation_turns_their_emitter() {
        for (flags, all_round) in [(0x100, true), (0, true), (0x40, false), (0x140, false)] {
            let mut m = fountain_with(
                "Normal",
                &[("lifeexp", 2.0), ("velocity", 0.0), ("birthrate", 30.0)],
            );
            let NodeKind::Emitter(em) = &mut m.nodes[1].kind else { unreachable!() };
            em.flags = flags;
            let mut p = Particles::new(&m);
            // (The emitter's place in the model as the dummy turns: the
            // pose the model's animation gives it.)
            let at = |t: f32| {
                let turn = Mat4::from_rotation_z(t * std::f32::consts::TAU);
                vec![Mat4::IDENTITY, turn * Mat4::from_translation(Vec3::X)]
            };
            let place = Mat4::from_translation(Vec3::new(10.0, 0.0, 0.0));
            let mut t = 0.0;
            // (Past a whole turn, the emitter an eighth or so on: off the
            // quarters' edges.)
            while t < 1.1 {
                p.update(&m, None, t, 0.05, &at(t), place);
                t += 0.05;
            }
            let eye =
                Mat4::look_at_rh(Vec3::new(10.0, 0.0, 10.0), Vec3::new(10.0, 0.0, 0.0), Vec3::Y);
            let b = p.batches(&m, None, t, &at(t), place, eye);
            // (Each particle's middle, about the model's origin.)
            let angles: Vec<f32> = b[0]
                .vertices
                .chunks(6)
                .map(|q| {
                    let c = q.iter().fold(Vec3::ZERO, |a, v| a + Vec3::from(v.pos)) / 6.0;
                    (c.y).atan2(c.x - 10.0)
                })
                .collect();
            let quarters: std::collections::BTreeSet<i32> = angles
                .iter()
                .map(|a| ((a / std::f32::consts::FRAC_PI_2).floor() as i32).rem_euclid(4))
                .collect();
            assert_eq!(
                quarters.len(),
                if all_round { 4 } else { 1 },
                "{flags:#x}: all round the circle or at the emitter, {} particles",
                angles.len()
            );
        }
        // Kept ones go with the model where it moves; the others stay.
        for (flags, follows) in [(0x40, true), (0x100, true), (0, false)] {
            let mut m = fountain_with("Normal", &[("lifeexp", 5.0), ("velocity", 0.0)]);
            let NodeKind::Emitter(em) = &mut m.nodes[1].kind else { unreachable!() };
            em.flags = flags;
            let pose = crate::rest_pose(&m);
            let mut p = Particles::new(&m);
            p.update(&m, None, 0.0, 0.2, &pose, Mat4::IDENTITY);
            p.stop();
            let moved = Mat4::from_translation(Vec3::new(5.0, 0.0, 0.0));
            p.update(&m, None, 0.0, 0.1, &pose, moved);
            let eye = Mat4::look_at_rh(Vec3::new(0.0, -5.0, 1.0), Vec3::ZERO, Vec3::Z);
            let b = p.batches(&m, None, 0.0, &pose, moved, eye);
            let x =
                b[0].vertices.iter().map(|v| v.pos[0]).sum::<f32>() / b[0].vertices.len() as f32;
            assert_eq!(x > 2.5, follows, "{flags:#x}: {x}");
        }
    }

    /// Stopped, a simulation makes no more and its particles live out
    /// their lives; a looping Single emitter's goes at once.
    #[test]
    fn stopped_particles_live_out_their_lives() {
        let m = fountain_with("Normal", &[("lifeexp", 1.0)]);
        let pose = crate::rest_pose(&m);
        let mut p = Particles::new(&m);
        for _ in 0..10 {
            p.update(&m, None, 0.0, 0.1, &pose, Mat4::IDENTITY);
        }
        let had = p.emitters[0].particles.len();
        p.stop();
        assert!(p.stopped() && p.live());
        p.update(&m, None, 0.0, 0.5, &pose, Mat4::IDENTITY);
        let left = p.emitters[0].particles.len();
        assert!(left > 0 && left < had, "{had} then {left}: none born, the oldest gone");
        for _ in 0..3 {
            p.update(&m, None, 0.0, 0.25, &pose, Mat4::IDENTITY);
        }
        assert!(!p.live(), "all lived out");
        let mut single = fountain_with("Normal", &[]);
        let NodeKind::Emitter(em) = &mut single.nodes[1].kind else { unreachable!() };
        (em.update, em.looping) = ("Single".into(), true);
        let mut p = Particles::new(&single);
        p.update(&single, None, 0.0, 0.1, &pose, Mat4::IDENTITY);
        assert!(p.live());
        p.stop();
        assert!(!p.live(), "a looping Single's goes with its model");
    }

    /// `fountain` with `params` set (replacing its own).
    fn fountain_with(render: &str, params: &[(&str, f32)]) -> Model {
        let mut m = fountain();
        if let NodeKind::Emitter(e) = &mut m.nodes[1].kind {
            e.render = render.into();
            e.blend = "Normal".into();
        }
        for (name, v) in params {
            m.nodes[1].controllers.retain(|c| c.name != *name);
            m.nodes[1].controllers.push(Controller::constant(name, &[*v]));
        }
        m
    }

    /// A Fountain emitter's birthrate under 1 a second makes no particle,
    /// as in the client (`client_render.rs`'s
    /// `reading_particle_turn_and_birth`: 0.5 and 0.667 none, ASCII or
    /// compiled, 1.5 one and a half a second).
    #[test]
    fn a_birthrate_under_one_makes_none() {
        for (rate, want) in [(0.5f32, 0..=0), (0.99, 0..=0), (1.5, 14..=15)] {
            let m = fountain_with("Normal", &[("birthrate", rate), ("lifeexp", 20.0)]);
            let pose = crate::rest_pose(&m);
            let mut p = Particles::new(&m);
            for _ in 0..100 {
                p.update(&m, None, 0.0, 0.1, &pose, Mat4::IDENTITY);
            }
            let n = p.emitters[0].particles.len();
            assert!(want.contains(&n), "birthrate {rate}: {n} in 10 s");
        }
    }

    /// A `Motion_Blur` particle is twice its size across and streaks
    /// behind it as the client's (`reading_motion_blur_single`): its tail
    /// follows `0.76 × blurlength` s behind, faded out; with `blurlength`
    /// 0 it isn't drawn.
    #[test]
    fn a_motion_blurred_particle_streaks_behind_it() {
        let view = Mat4::look_at_rh(Vec3::new(0.0, -5.0, 1.0), Vec3::ZERO, Vec3::Z);
        let streak = |blur: f32| -> Option<(f32, f32, [f32; 2])> {
            let m = fountain_with(
                "Motion_Blur",
                &[
                    ("birthrate", 1.0),
                    ("lifeexp", 5.0),
                    ("velocity", 2.0),
                    ("sizestart", 0.12),
                    ("sizeend", 0.12),
                    ("blurlength", blur),
                ],
            );
            let pose = crate::rest_pose(&m);
            let mut p = Particles::new(&m);
            // (One born in the first second, 0.9 s old.)
            for _ in 0..19 {
                p.update(&m, None, 0.0, 0.1, &pose, Mat4::IDENTITY);
            }
            assert_eq!(p.emitters[0].particles.len(), 1);
            let b = p.batches(&m, None, 0.0, &pose, Mat4::IDENTITY, view);
            let v = b.first().map(|b| b.vertices.clone()).unwrap_or_default();
            if v.is_empty() {
                return None;
            }
            let z: Vec<f32> = v.iter().map(|v| v.pos[2]).collect();
            let x: Vec<f32> = v.iter().map(|v| v.pos[0]).collect();
            let span = |s: &[f32]| {
                s.iter().copied().fold(f32::MIN, f32::max)
                    - s.iter().copied().fold(f32::MAX, f32::min)
            };
            Some((span(&z), span(&x), [v[0].color[3], v[2].color[3]]))
        };
        // (Born as the first second ended: 0.9 s old.)
        let age = 0.9;
        for (blur, want) in [(1.0f32, 1.3f32), (0.25, 0.56)] {
            let (long, wide, [tail, head]) = streak(blur).unwrap();
            let tau = 0.76 * blur;
            let trail = 2.0 * tau * (1.0 - (-age / tau).exp());
            assert!((long - (0.24 + trail)).abs() < 1e-3, "blurlength {blur}: {long}");
            assert!(
                (long - want).abs() < 0.1,
                "blurlength {blur}: {long} against the client's {want}"
            );
            assert!((wide - 0.24).abs() < 1e-3, "twice its size across: {wide}");
            assert_eq!((tail, head), (0.0, 1.0), "faded out at its tail");
        }
        assert!(streak(0.0).is_none(), "none with blurlength 0");
    }

    /// A spinning particle starts upright and turns by `particleRot`
    /// radians a second, anticlockwise as seen; a Normal emitter's
    /// particles are drawn in the order they were born, the newest last
    /// (`reading_particle_spin_and_order`).
    #[test]
    fn spinning_particles_start_upright_and_the_newest_is_drawn_last() {
        let view = Mat4::look_at_rh(Vec3::new(0.0, -5.0, 1.0), Vec3::ZERO, Vec3::Z);
        let m = fountain_with(
            "Normal",
            &[("birthrate", 1.0), ("lifeexp", 10.0), ("velocity", 0.25), ("particlerot", 0.25)],
        );
        let pose = crate::rest_pose(&m);
        let mut p = Particles::new(&m);
        for _ in 0..41 {
            p.update(&m, None, 0.0, 0.1, &pose, Mat4::IDENTITY);
        }
        let ages: Vec<f32> = p.emitters[0].particles.iter().map(|q| q.age).collect();
        assert!(ages.len() >= 4 && ages.windows(2).all(|w| w[0] > w[1]), "{ages:?}");
        let b = p.batches(&m, None, 0.0, &pose, Mat4::IDENTITY, view);
        for (q, v) in p.emitters[0].particles.iter().zip(b[0].vertices.as_chunks::<6>().0) {
            let right = Vec3::from(v[1].pos) - Vec3::from(v[0].pos);
            let angle = right.z.atan2(right.x);
            assert!((angle - 0.25 * q.age).abs() < 0.02, "age {}: turned {angle}", q.age);
        }
    }

    /// A flip-book's first frame is the picture's top left (the last row
    /// of v), and its frames go along a row, then down.
    #[test]
    fn a_flip_book_begins_at_the_picture_s_top_left() {
        let at = |frame| cell(frame, 4, 2).0;
        assert_eq!(at(0), Vec2::new(0.0, 0.5));
        assert_eq!(at(3), Vec2::new(0.75, 0.5));
        assert_eq!(at(4), Vec2::new(0.0, 0.0));
        assert_eq!(cell(7, 4, 2), (Vec2::new(0.75, 0.0), Vec2::new(1.0, 0.5)));
        // (One cell: the whole picture.)
        assert_eq!(cell(0, 1, 1), (Vec2::ZERO, Vec2::ONE));
    }

    #[test]
    fn a_fountain_spawns_rises_and_expires() {
        let m = fountain();
        let pose = crate::rest_pose(&m);
        let mut p = Particles::new(&m);
        for _ in 0..10 {
            p.update(&m, None, 0.0, 0.1, &pose, Mat4::IDENTITY);
        }
        let n = p.emitters[0].particles.len();
        assert!((8..=10).contains(&n), "{n} particles after a second");
        // Newborn particles are still at the emitter; older ones have risen.
        assert!(p.emitters[0].particles.iter().all(|q| q.pos.z >= 0.0 && q.age <= 1.0));
        assert!(p.emitters[0].particles.iter().any(|q| q.pos.z > 0.5));
        let b = p.batches(
            &m,
            None,
            0.0,
            &pose,
            Mat4::IDENTITY,
            Mat4::look_at_rh(Vec3::new(0.0, -5.0, 1.0), Vec3::ZERO, Vec3::Z),
        );
        assert_eq!(b[0].vertices.len(), n * 6);
        assert_eq!(b[0].blend, ParticleBlend::Lighten);
        for _ in 0..20 {
            p.update(&m, None, 0.0, 0.1, &pose, Mat4::IDENTITY);
        }
        assert!(p.emitters[0].particles.iter().all(|q| q.age <= 1.0));
    }

    /// `Aligned_to_World_Z` particles stand (a shaft of light's beam);
    /// `Billboard_to_World_Z` ones lie flat (the glow at its foot), as the
    /// client draws them.
    #[test]
    fn world_z_particles_stand_or_lie() {
        let heights = |render: &str| -> f32 {
            let mut m = fountain();
            if let NodeKind::Emitter(e) = &mut m.nodes[1].kind {
                e.render = render.into();
            }
            let pose = crate::rest_pose(&m);
            let mut p = Particles::new(&m);
            p.update(&m, None, 0.0, 0.1, &pose, Mat4::IDENTITY);
            p.update(&m, None, 0.0, 0.1, &pose, Mat4::IDENTITY);
            let view = Mat4::look_at_rh(Vec3::new(0.0, -5.0, 1.0), Vec3::ZERO, Vec3::Z);
            let b = p.batches(&m, None, 0.0, &pose, Mat4::IDENTITY, view);
            let z: Vec<f32> = b[0].vertices[..6].iter().map(|v| v.pos[2]).collect();
            z.iter().copied().fold(f32::MIN, f32::max) - z.iter().copied().fold(f32::MAX, f32::min)
        };
        assert!(heights("Aligned_to_World_Z") > 0.2, "upright");
        assert!(heights("Billboard_to_World_Z") < 1e-4, "flat");
        assert!(heights("Billboard_to_Local_Z") < 1e-4, "flat when the emitter is not rotated");
    }

    /// Even when the emitter points down, World Z particles face up.
    /// The eye is between the first particle and the one just born.
    #[test]
    fn world_z_tests_each_particle_at_its_own_height() {
        let mut m = fountain_with("Billboard_to_World_Z", &[]);
        let pose = crate::rest_pose(&m);
        let mut p = Particles::new(&m);
        let down = Mat4::from_rotation_x(std::f32::consts::PI);
        for _ in 0..2 {
            p.update(&m, None, 0.0, 0.1, &pose, down);
        }
        let eye = Vec3::new(0.0, -5.0, -0.05);
        let view = Mat4::look_at_rh(eye, eye + Vec3::Y, Vec3::Z);
        let front = p.batches(&m, None, 0.0, &pose, down, view);
        assert_eq!(front[0].vertices.len(), 6);
        assert!(front[0].vertices.iter().all(|v| v.pos[2] < eye.z));
        let NodeKind::Emitter(e) = &mut m.nodes[1].kind else { unreachable!() };
        e.two_sided = true;
        let both = p.batches(&m, None, 0.0, &pose, down, view);
        assert_eq!(both[0].vertices.len(), 12);
    }

    /// A `Billboard_to_Local_Z` particle lies in its emitter's local XY
    /// plane, facing along the emitter's Z axis. This holds however the
    /// emitter is rotated and wherever the camera is.
    #[test]
    fn a_local_z_particle_lies_in_its_emitter_s_plane() {
        let mut m = fountain();
        if let NodeKind::Emitter(e) = &mut m.nodes[1].kind {
            e.render = "Billboard_to_Local_Z".into();
        }
        let pose = crate::rest_pose(&m);
        let mut p = Particles::new(&m);
        p.update(&m, None, 0.0, 0.1, &pose, Mat4::IDENTITY);
        p.update(&m, None, 0.0, 0.1, &pose, Mat4::IDENTITY);
        // Not rotated, and rotated 90 degrees about X (so its Z points along -Y).
        let tipped = Mat4::from_rotation_x(std::f32::consts::FRAC_PI_2);
        for (turn, normal) in [(Mat4::IDENTITY, Vec3::Z), (tipped, Vec3::NEG_Y)] {
            // (Both in front of it: seen from behind or edge-on it isn't drawn.)
            for eye in [Vec3::new(0.0, -5.0, 1.0), Vec3::new(5.0, -3.0, 4.0)] {
                let view = Mat4::look_at_rh(eye, Vec3::ZERO, Vec3::Z);
                let b = p.batches(&m, None, 0.0, &pose, turn, view);
                let v = &b[0].vertices[..6];
                let (bl, br, tr) =
                    (Vec3::from(v[0].pos), Vec3::from(v[1].pos), Vec3::from(v[2].pos));
                let facing = (br - bl).cross(tr - br).normalize();
                assert!(facing.dot(normal).abs() > 0.999, "{normal} from {eye}: {facing}");
            }
        }
        // Seen from behind, nothing; unless it is two-sided.
        let below = Mat4::look_at_rh(Vec3::new(0.0, -1.0, -5.0), Vec3::ZERO, Vec3::Z);
        let drawn = |m: &Model| {
            p.batches(m, None, 0.0, &pose, Mat4::IDENTITY, below)
                .iter()
                .any(|b| !b.vertices.is_empty())
        };
        assert!(!drawn(&m), "its back");
        if let NodeKind::Emitter(e) = &mut m.nodes[1].kind {
            e.two_sided = true;
        }
        assert!(drawn(&m), "two-sided");
    }

    /// An upright (`Aligned_to_World_Z`) particle is turned about Z to the
    /// eye, whichever way the emitter is turned: the client shows it face
    /// on and the same way round from every side (`client_render.rs`'s
    /// `upright_particles_look`).
    #[test]
    fn an_upright_particle_turns_to_the_eye() {
        let mut m = fountain();
        if let NodeKind::Emitter(e) = &mut m.nodes[1].kind {
            e.render = "Aligned_to_World_Z".into();
        }
        let pose = crate::rest_pose(&m);
        let mut p = Particles::new(&m);
        p.update(&m, None, 0.0, 0.1, &pose, Mat4::IDENTITY);
        p.update(&m, None, 0.0, 0.1, &pose, Mat4::IDENTITY);
        // The emitter turned a quarter about Z, seen from the south and
        // from the east.
        let turned = Mat4::from_rotation_z(std::f32::consts::FRAC_PI_2);
        for eye in [Vec3::new(0.0, -5.0, 1.0), Vec3::new(5.0, 0.0, 1.0)] {
            let view = Mat4::look_at_rh(eye, Vec3::ZERO, Vec3::Z);
            let b = p.batches(&m, None, 0.0, &pose, turned, view);
            let v = &b[0].vertices[..6];
            let (bl, br) = (Vec3::from(v[0].pos), Vec3::from(v[1].pos));
            let right = (br - bl).normalize();
            let to_eye = (eye * Vec3::new(1.0, 1.0, 0.0)).normalize();
            assert!(right.dot(to_eye).abs() < 1e-3, "face on from {eye}: {right}");
            // Its first column on the left as seen.
            let seen_right = Vec3::Z.cross(to_eye);
            assert!(right.dot(seen_right) > 0.99, "the right way round from {eye}");
        }
    }

    /// Thrown down from 1.5 m (the emitter turned upside down), as the
    /// client was measured: a bounce keeps 0.8 of the speed along the ground
    /// and 0.8 × `bounce_co` off it.
    #[test]
    fn bouncing_particles() {
        let bouncy =
            Emitter { update: "Single".into(), flags: 0x10, looping: true, ..Default::default() };
        let mut m = emitter(bouncy, &[("mass", 1.0), ("bounce_co", 0.5)]);
        m.nodes[1].position = [0.0, 0.0, 1.5];
        let pose = crate::rest_pose(&m);
        let mut p = Particles::new(&m);
        p.update(&m, None, 0.0, 0.0, &pose, Mat4::IDENTITY);
        p.emitters[0].particles[0].vel = Vec3::new(1.0, 0.0, 0.0);
        // Falling 1.5 m takes 0.553 s; the first bounce comes at 5.42 m/s.
        let mut top_after = 0.0f32;
        let mut bounced = false;
        for _ in 0..2000 {
            p.update(&m, None, 0.0, 0.001, &pose, Mat4::IDENTITY);
            let q = &p.emitters[0].particles[0];
            assert!(q.pos.z >= 0.0, "never under the ground");
            bounced |= q.vel.z > 0.0;
            if bounced {
                top_after = top_after.max(q.pos.z);
            }
        }
        // Up at 0.4 × 5.42 m/s: (0.4)² × 1.5 = 0.24 m.
        assert!((top_after - 0.24).abs() < 0.02, "{top_after}");
        let q = &p.emitters[0].particles[0];
        assert!(q.pos.x > 0.8 && q.pos.x < 1.1, "came to rest about 1 m out: {}", q.pos.x);
        // Without the flag, it falls through.
        let mut m2 = m.clone();
        if let NodeKind::Emitter(e) = &mut m2.nodes[1].kind {
            e.flags = 0;
        }
        let mut p = Particles::new(&m2);
        for _ in 0..100 {
            p.update(&m2, None, 0.0, 0.01, &pose, Mat4::IDENTITY);
        }
        assert!(p.emitters[0].particles[0].pos.z < 0.0);
    }

    #[test]
    fn tinted_emitters_say_where_they_are() {
        let mut m = fountain();
        m.nodes[1].position = [1.0, 2.0, 3.0];
        let pose = crate::rest_pose(&m);
        let view = Mat4::look_at_rh(Vec3::new(0.0, -5.0, 1.0), Vec3::ZERO, Vec3::Z);
        let mut p = Particles::new(&m);
        p.update(&m, None, 0.0, 0.5, &pose, Mat4::IDENTITY);
        assert_eq!(p.batches(&m, None, 0.0, &pose, Mat4::IDENTITY, view)[0].tint, None);
        if let NodeKind::Emitter(e) = &mut m.nodes[1].kind {
            e.flags |= 0x8;
        }
        let at = Mat4::from_translation(Vec3::new(10.0, 0.0, 0.0));
        let b = p.batches(&m, None, 0.0, &pose, at, view);
        assert_eq!(b[0].tint, Some(Vec3::new(11.0, 2.0, 3.0)));
    }

    /// An emitter (root dummy, emitter, reference child 2 m below).
    fn emitter(e: Emitter, params: &[(&str, f32)]) -> Model {
        let mut root = Node::new("m", NodeKind::Dummy);
        root.children = vec![1];
        let mut n = Node::new("em", NodeKind::Emitter(e));
        n.parent = Some(0);
        n.children = vec![2];
        for (name, v) in params {
            n.controllers.push(Controller::constant(name, &[*v]));
        }
        let mut r = Node::new("target", NodeKind::Reference(Default::default()));
        r.parent = Some(1);
        r.position = [0.0, 0.0, -2.0];
        Model { name: "m".into(), nodes: vec![root, n, r], ..Default::default() }
    }

    #[test]
    fn lightning_strikes_its_target() {
        let e =
            Emitter { update: "Lightning".into(), render: "Linked".into(), ..Default::default() };
        let m = emitter(
            e,
            &[
                ("birthrate", 3.0),
                ("lightningradius", 0.1),
                ("lightningscale", 1.0),
                ("sizestart", 0.2),
            ],
        );
        let pose = crate::rest_pose(&m);
        let mut p = Particles::new(&m);
        p.update(&m, None, 0.0, 0.1, &pose, Mat4::IDENTITY);
        let bolt = &p.emitters[0].bolt;
        assert_eq!(bolt.len(), 9, "three halvings: eight segments");
        assert_eq!(bolt[0], Vec3::ZERO);
        assert!(bolt[8].distance(Vec3::new(0.0, 0.0, -2.0)) <= 0.1 * 3f32.sqrt() + 1e-5);
        assert!(bolt.iter().any(|q| q.x != 0.0 || q.y != 0.0), "jagged");
        assert!(p.live());
        let view = Mat4::look_at_rh(Vec3::new(0.0, -5.0, -1.0), Vec3::new(0.0, 0.0, -1.0), Vec3::Z);
        let b = p.batches(&m, None, 0.0, &pose, Mat4::IDENTITY, view);
        assert_eq!(b[0].vertices.len(), 8 * 6);
        // Soft by its size, as the client's bolts are
        // (`reading_soft_particles_of_lightning_and_linked`: 20 at 0.5).
        assert!((b[0].softness - 10.0 / 0.2).abs() < 1e-3, "{}", b[0].softness);
        p.clear_non_chunk_particles();
        assert!(!p.live());
        p.update(&m, None, 0.0, 0.1, &pose, Mat4::IDENTITY);
        assert!(p.live(), "clearing a bolt lets it strike again");
    }

    #[test]
    fn a_beam_moves_both_ends_without_restriking() {
        let e =
            Emitter { update: "Lightning".into(), render: "Linked".into(), ..Default::default() };
        let m = emitter(
            e,
            &[
                ("birthrate", 3.0),
                ("lightningradius", 1.0),
                ("lightningscale", 1.0),
                ("lightningdelay", 0.5),
            ],
        );
        let pose = crate::rest_pose(&m);
        let mut p = Particles::new(&m);
        let mut step = |ends, dt| {
            p.update_with_beam(&m, None, 0.0, dt, &pose, Mat4::IDENTITY, Some(ends));
            p.emitters[0].bolt.clone()
        };
        let first = step([Vec3::ZERO, Vec3::Y * 4.0], 0.0);
        let ends = [Vec3::X, Vec3::Y * 4.0 + Vec3::Z];
        let moved = step(ends, 0.25);
        assert_eq!([moved[0], moved[8]], ends);
        for i in 0..=8 {
            let shift = Vec3::X.lerp(Vec3::Z, i as f32 / 8.0);
            assert!(moved[i].distance(first[i] + shift) < 1e-5);
        }
        let next = step(ends, 0.25);
        assert_eq!([next[0], next[8]], ends);
        assert_ne!(next[4], moved[4], "a new strike after the delay");
    }

    #[test]
    fn point_to_point_particles_reach_the_target() {
        let target = Vec3::new(0.0, 0.0, -2.0);
        // Gravity: pulled in, overshooting and swinging back (drag 1).
        let gravity = Emitter {
            update: "Fountain".into(),
            render: "Normal".into(),
            flags: 0x1,
            ..Default::default()
        };
        let m = emitter(
            gravity,
            &[("birthrate", 20.0), ("lifeexp", 3.0), ("grav", 4.0), ("drag", 0.5)],
        );
        let pose = crate::rest_pose(&m);
        let mut p = Particles::new(&m);
        for _ in 0..30 {
            p.update(&m, None, 0.0, 0.1, &pose, Mat4::IDENTITY);
        }
        let old: Vec<&Particle> = p.emitters[0].particles.iter().filter(|q| q.age > 1.5).collect();
        assert!(!old.is_empty());
        assert!(old.iter().all(|q| q.pos.distance(target) < 1.5), "pulled towards the target");
        // Bezier: at the target after combinetime.
        let bezier_em = Emitter {
            update: "Fountain".into(),
            render: "Normal".into(),
            flags: 0x1 | 0x2,
            ..Default::default()
        };
        let m = emitter(
            bezier_em,
            &[("birthrate", 10.0), ("lifeexp", 2.0), ("combinetime", 1.0), ("p2p_bezier2", 1.0)],
        );
        let mut p = Particles::new(&m);
        for _ in 0..15 {
            p.update(&m, None, 0.0, 0.1, &pose, Mat4::IDENTITY);
        }
        for q in &p.emitters[0].particles {
            if q.age >= 1.0 {
                assert!(q.pos.distance(target) < 1e-4, "arrived: {:?}", q.pos);
            } else if q.age > 0.0 {
                assert!(q.pos.z > -2.0 && q.pos.distance(target) > 1e-4, "on the way");
            }
        }
    }

    #[test]
    fn point_to_point_beams_steer_toward_the_current_world_target() {
        // The reference is 2 m below. The live target moves from 2 m
        // east to 6 m north while the same particles are traveling.
        for flags in [0x41, 0x403, 0x1, 0x43, 0x101, 0x103] {
            let fountain = Emitter {
                update: "Fountain".into(),
                render: "Normal".into(),
                flags,
                ..Default::default()
            };
            let mut m = emitter(
                fountain,
                &[
                    ("birthrate", 4.0),
                    ("lifeexp", 2.0),
                    ("combinetime", 0.5),
                    ("p2p_bezier2", 1.0),
                    ("grav", 4.0),
                    ("drag", 1.0),
                ],
            );
            m.nodes[1].position = [1.0, 0.0, 0.5];
            let pose = crate::rest_pose(&m);
            let from = Vec3::new(7., -3., 1.);
            let at =
                Mat4::from_translation(from) * Mat4::from_rotation_z(std::f32::consts::FRAC_PI_2);
            let world = at * pose[1];
            let origin = world.w_axis.truncate();
            let mut p = Particles::new(&m);
            let mut advance = |target| {
                p.update_with_beam(&m, None, 0., 0.25, &pose, at, Some([from, target]));
                let q = &p.emitters[0].particles[0];
                if flags & 0x140 != 0 { world.transform_point3(q.pos) } else { q.pos }
            };
            let first = origin + Vec3::X * 2.;
            let moved = origin + Vec3::Y * 6.;
            assert!(advance(first).distance(origin) < 1e-5, "keep the emitter offset");
            let halfway = advance(first);
            let next = advance(moved);
            if flags & 2 != 0 {
                // At u = 0.5 the source tangent has weight 3/8.
                let bend = origin + Vec3::X + Vec3::Z * 0.375;
                assert!(halfway.distance(bend) < 1e-5, "{flags:#x} bend {halfway}");
                assert!(next.distance(moved) < 1e-5, "{flags:#x} arrival {next}");
            } else {
                // Acceleration 4 m/s² adds 1 m/s in each quarter second.
                assert!(halfway.distance(origin + Vec3::X * 0.25) < 1e-5, "{flags:#x} first pull");
                let velocity = Vec3::X + (moved - halfway).normalize();
                let want = halfway + velocity * 0.25;
                assert!(next.distance(want) < 1e-5, "{flags:#x} new pull {next} vs {want}");
            }
        }
    }

    /// The parameters found once as the simulation is made are the model's
    /// by their names (as they were looked up, by name, each frame), an
    /// animation's key of one decides over them, and the emitter's words
    /// are read whatever their case.
    #[test]
    fn parameters_found_once_are_the_model_s_by_name() {
        let e = Emitter {
            update: "FOUNTAIN".into(),
            render: "Billboard_To_Local_Z".into(),
            blend: "Punch-Through".into(),
            chunk: Some("Plc_Chunk_W01".into()),
            ..Default::default()
        };
        // Every parameter its own value (its place among the names, and a
        // half), but two the model has none of.
        let absent = [P::LightningSubdiv as usize, P::Drag as usize];
        let values: Vec<(&str, f32)> = (NAMES.iter().enumerate())
            .filter(|(i, _)| !absent.contains(i))
            .map(|(i, name)| (*name, i as f32 + 0.5))
            .collect();
        let mut m = emitter(e, &values);
        m.nodes[1].controllers.push(Controller::constant("colorstart", &[0.1, 0.2, 0.3]));
        m.nodes[1].controllers.push(Controller::constant("colorend", &[0.4, 0.5]));
        let p = Particles::new(&m);
        let sim = &p.emitters[0];
        assert_eq!(
            (sim.update, sim.render, sim.blend),
            (Update::Fountain, Render::BillboardToLocalZ, ParticleBlend::PunchThrough)
        );
        assert_eq!(sim.chunk.as_deref(), Some("plc_chunk_w01"));
        for (i, name) in NAMES.iter().enumerate() {
            let by_name = m.nodes[1].value(name).and_then(|v| v.first().copied());
            assert_eq!(sim.rest[i], by_name, "{name}");
            assert_eq!(by_name.is_none(), absent.contains(&i), "{name}");
        }
        assert_eq!(param(sim, None, P::Velocity, 9.0), P::Velocity as usize as f32 + 0.5);
        assert_eq!(param(sim, None, P::Drag, 1.0), 1.0, "the default where the model has none");
        assert_eq!(param_opt(sim, None, P::LightningSubdiv), None);
        assert_eq!(color(sim, None, false, Vec3::ONE), Vec3::new(0.1, 0.2, 0.3));
        assert_eq!(color(sim, None, true, Vec3::ONE), Vec3::ONE, "two values are no color");
        // An animation's key decides, at its time.
        let key = Controller {
            name: "velocity".into(),
            times: vec![0.0, 1.0],
            values: vec![2.0, 4.0],
            columns: 1,
            ..Default::default()
        };
        let node = AnimNode { name: "EM".into(), controllers: vec![key], ..Default::default() };
        assert_eq!(param(sim, Some((&node, 0.5)), P::Velocity, 9.0), 3.0);
        assert_eq!(param(sim, Some((&node, 0.5)), P::Mass, 9.0), P::Mass as usize as f32 + 0.5);
        // (Words that are none of them: no particles; facing the camera.)
        assert_eq!((Update::of("Fountains"), Render::of("")), (Update::Other, Render::Normal));
        assert_eq!(blend_of("LIGHTEN"), ParticleBlend::Lighten);
    }

    /// A looping Single emitter's one particle never dies: it goes with
    /// its emitter when the object is moved or turned (it stayed where it
    /// was born until the area was read again). A fountain's particles
    /// stay where they were born, as before.
    #[test]
    fn a_looping_single_particle_goes_with_its_emitter() {
        let single = Emitter {
            update: "Single".into(),
            render: "Normal".into(),
            looping: true,
            ..Default::default()
        };
        let m = emitter(single, &[("sizestart", 0.5), ("xsize", 200.0)]);
        let pose = crate::rest_pose(&m);
        let view = Mat4::look_at_rh(Vec3::new(0.0, -20.0, 1.0), Vec3::ZERO, Vec3::Z);
        let middle = |p: &Particles, at: Mat4| {
            let b = p.batches(&m, None, 0.0, &pose, at, view);
            assert_eq!(b[0].vertices.len(), 6, "one particle");
            // (A quad's two triangles: its corners 0, 1, 2 and 5.)
            let v = |i: usize| Vec3::from(b[0].vertices[i].pos);
            (v(0) + v(1) + v(2) + v(5)) / 4.0
        };
        let here = Mat4::from_translation(Vec3::new(1.0, 2.0, 0.0));
        let mut p = Particles::new(&m);
        p.update(&m, None, 0.0, 0.1, &pose, here);
        let born = middle(&p, here);
        // (Somewhere along its emitter's two meters of X.)
        let local = born - Vec3::new(1.0, 2.0, 0.0);
        assert!(local.x.abs() <= 1.0 && local.y.abs() < 1e-4 && local.z.abs() < 1e-4, "{local}");
        // Dragged 5 m and turned a quarter: the particle where its emitter
        // has it now.
        let there = Mat4::from_translation(Vec3::new(6.0, 2.0, 0.0))
            * Mat4::from_rotation_z(std::f32::consts::FRAC_PI_2);
        p.update(&m, None, 0.0, 0.1, &pose, there);
        let moved = middle(&p, there);
        let want = there.transform_point3(local);
        assert!(moved.abs_diff_eq(want, 1e-4), "{moved} for {want}");
        // And still, where the emitter stays.
        p.update(&m, None, 0.0, 0.1, &pose, there);
        assert!(middle(&p, there).abs_diff_eq(want, 1e-4));
        // A fountain's stay where they were born.
        let f = fountain_with("Normal", &[("velocity", 0.0)]);
        let pose = crate::rest_pose(&f);
        let mut p = Particles::new(&f);
        p.update(&f, None, 0.0, 0.2, &pose, here);
        let before: Vec<Vec3> = p.emitters[0].particles.iter().map(|q| q.pos).collect();
        assert!(!before.is_empty());
        p.update(&f, None, 0.0, 0.0, &pose, there);
        let after: Vec<Vec3> = p.emitters[0].particles.iter().map(|q| q.pos).collect();
        assert_eq!(after[..before.len()], before[..]);
    }

    /// Simulations of one model made with different seeds move each by
    /// itself (with the one seed, an area's torches were copies of one
    /// another, moved over); the same seed repeats, and a simulation made
    /// without one is the same each time, as the pictures' tests need.
    #[test]
    fn a_seed_gives_a_simulation_its_own_particles() {
        let m = fountain_with("Normal", &[("spread", 3.0), ("randvel", 2.0), ("xsize", 50.0)]);
        let pose = crate::rest_pose(&m);
        let run = |mut p: Particles| -> Vec<Vec3> {
            for _ in 0..10 {
                p.update(&m, None, 0.0, 0.1, &pose, Mat4::IDENTITY);
            }
            p.emitters[0].particles.iter().map(|q| q.pos).collect()
        };
        let (a, b) = (run(Particles::new_seeded(&m, 1)), run(Particles::new_seeded(&m, 2)));
        assert_eq!(a.len(), b.len());
        assert!(a.iter().zip(&b).all(|(p, q)| !p.abs_diff_eq(*q, 1e-3)), "each its own");
        assert_eq!(run(Particles::new_seeded(&m, 1)), a, "the same seed repeats");
        assert_eq!(run(Particles::new(&m)), run(Particles::new(&m)));
        assert_ne!(run(Particles::new_seeded(&m, 0)), a);
        // (Seeds one apart, as objects' numbers are: no two alike.)
        let firsts: Vec<Vec3> =
            (0..64).map(|seed| run(Particles::new_seeded(&m, seed))[0]).collect();
        for (i, p) in firsts.iter().enumerate() {
            assert!(firsts[..i].iter().all(|q| !q.abs_diff_eq(*p, 1e-4)), "seed {i}");
        }

        // Restarting dust must not make it follow the stone born beside it.
        let mut mixed = m;
        mixed.nodes.push(mixed.nodes[1].clone());
        mixed.nodes[0].children.push(2);
        let NodeKind::Emitter(stone) = &mut mixed.nodes[1].kind else { unreachable!() };
        stone.chunk = Some("stone".into());
        let pose = crate::rest_pose(&mixed);
        let mut p = Particles::new(&mixed);
        p.update(&mixed, None, 0.0, 0.1, &pose, Mat4::IDENTITY);
        p.clear_non_chunk_particles();
        p.update(&mixed, None, 0.0, 0.1, &pose, Mat4::IDENTITY);
        assert_ne!(p.emitters[0].particles[1].pos, p.emitters[1].particles[0].pos);
    }

    /// An emitter scaled where it stands (a tail at its appearance's
    /// `WING_TAIL_SCALE`, a placeable's visual transform) throws particles
    /// as much bigger, as fast: as the client draws them
    /// (`client_render/part_emitters.rs`).
    #[test]
    fn a_scaled_emitter_throws_bigger_particles_as_fast() {
        let rising =
            Emitter { update: "Fountain".into(), render: "Normal".into(), ..Default::default() };
        let m = emitter(
            rising,
            &[
                ("birthrate", 10.0),
                ("lifeexp", 5.0),
                ("velocity", 1.0),
                ("sizestart", 0.1),
                ("sizeend", 0.1),
            ],
        );
        let pose = crate::rest_pose(&m);
        let view = Mat4::look_at_rh(Vec3::new(0.0, -5.0, 1.0), Vec3::ZERO, Vec3::Z);
        // (Each particle's quad: its width and its middle's height.)
        let quads = |scale: f32| {
            let at = Mat4::from_scale(Vec3::splat(scale));
            let mut p = Particles::new_seeded(&m, 1);
            p.update(&m, None, 0.0, 0.1, &pose, at);
            p.update(&m, None, 0.0, 1.0, &pose, at);
            let b = p.batches(&m, None, 0.0, &pose, at, view);
            let v = &b[0].vertices;
            let width = Vec3::from(v[1].pos).distance(Vec3::from(v[0].pos));
            let middle = (Vec3::from(v[0].pos) + Vec3::from(v[2].pos)) / 2.0;
            (width, middle.z)
        };
        let (one, three) = (quads(1.0), quads(3.0));
        assert!((one.0 - 0.1).abs() < 1e-4 && (three.0 - 0.3).abs() < 1e-4, "{one:?} {three:?}");
        assert!((one.1 - three.1).abs() < 1e-4, "as high a second in: {one:?} {three:?}");
        // Chunks too, at their models' own size times that (their size, 0.1, aside).
        let chunky = Emitter {
            update: "Fountain".into(),
            render: "Normal".into(),
            chunk: Some("rock".into()),
            ..Default::default()
        };
        let m = emitter(chunky, &[("birthrate", 10.0), ("lifeexp", 5.0), ("sizestart", 0.1)]);
        let at = Mat4::from_scale(Vec3::splat(2.0));
        let mut p = Particles::new(&m);
        p.update(&m, None, 0.0, 0.5, &pose, at);
        let chunks = p.chunks(&m, None, 0.0, &pose, at);
        let (scale, _, _) = chunks[0].transform.to_scale_rotation_translation();
        assert!((scale - Vec3::splat(2.0)).abs().max_element() < 1e-4, "{scale}");
    }

    #[test]
    fn chunks_and_trails() {
        let chunky = Emitter {
            update: "Fountain".into(),
            render: "Normal".into(),
            chunk: Some("Plc_Chunk_W01".into()),
            ..Default::default()
        };
        let m = emitter(
            chunky,
            &[("birthrate", 10.0), ("lifeexp", 5.0), ("sizestart", 0.1), ("sizeend", 0.1)],
        );
        let pose = crate::rest_pose(&m);
        let mut p = Particles::new(&m);
        for _ in 0..10 {
            p.update(&m, None, 0.0, 0.1, &pose, Mat4::IDENTITY);
        }
        let chunks = p.chunks(&m, None, 0.0, &pose, Mat4::IDENTITY);
        assert!(!chunks.is_empty() && chunks.iter().all(|c| c.model == "plc_chunk_w01"));
        let (scale, _, _) = chunks[0].transform.to_scale_rotation_translation();
        // (At the model's own size, not the emitter's 0.1:
        // `reading_chunk_size`.)
        assert!((scale - Vec3::ONE).abs().max_element() < 1e-4);
        // Chunks draw as models, not quads.
        let view = Mat4::look_at_rh(Vec3::new(0.0, -5.0, 1.0), Vec3::ZERO, Vec3::Z);
        assert!(p.batches(&m, None, 0.0, &pose, Mat4::IDENTITY, view).is_empty());

        // A trail: birthrate per metre moved, none standing still.
        let trail = Emitter {
            update: "Fountain".into(),
            render: "Normal".into(),
            spawntype: 1,
            ..Default::default()
        };
        let m = emitter(trail, &[("birthrate", 5.0), ("lifeexp", 10.0)]);
        let mut p = Particles::new(&m);
        for i in 0..=10 {
            p.update(&m, None, 0.0, 0.1, &pose, Mat4::IDENTITY);
            let _ = i;
        }
        assert!(p.emitters[0].particles.is_empty());
        for i in 1..=10 {
            let at = Mat4::from_translation(Vec3::new(i as f32 * 0.2, 0.0, 0.0));
            p.update(&m, None, 0.0, 0.1, &pose, at);
        }
        let n = p.emitters[0].particles.len();
        assert!((9..=10).contains(&n), "{n} particles over 2 m");
        p.clear_non_chunk_particles();
        assert!(!p.live());
        let at = Mat4::from_translation(Vec3::new(3.0, 0.0, 0.0));
        p.update(&m, None, 0.0, 0.1, &pose, at);
        assert_eq!(p.count(), 5, "the metre since the restart");
    }

    /// A chunk is born facing as its emitter does and turns about the
    /// emitter's z by `particlerot` radians a second, anticlockwise seen
    /// from above, as the client turns one (`reading_chunk_spin`: at 0.25,
    /// a chunk a second rising made a stair whose steps turn 14°); it was
    /// taken as turns a second, about an axis and from an angle of each
    /// chunk's own.
    #[test]
    fn a_chunk_turns_particlerot_radians_a_second_about_its_emitter_s_z() {
        let chunky = Emitter {
            update: "Fountain".into(),
            render: "Normal".into(),
            chunk: Some("mgchunk".into()),
            ..Default::default()
        };
        let m = emitter(
            chunky,
            &[("birthrate", 1.0), ("lifeexp", 10.0), ("velocity", 0.25), ("particlerot", 0.25)],
        );
        let pose = crate::rest_pose(&m);
        let mut p = Particles::new(&m);
        for _ in 0..40 {
            p.update(&m, None, 0.0, 0.1, &pose, Mat4::IDENTITY);
        }
        // Placed facing east (a quarter turn): born facing east too.
        let placed = Mat4::from_rotation_z(std::f32::consts::FRAC_PI_2);
        for (transform, facing) in [(Mat4::IDENTITY, 0.0), (placed, std::f32::consts::FRAC_PI_2)] {
            let chunks = p.chunks(&m, None, 0.0, &pose, transform);
            let ages: Vec<f32> = p.emitters[0].particles.iter().map(|q| q.age).collect();
            assert!(ages.len() >= 3 && ages.iter().any(|&a| a > 2.5), "{ages:?}");
            for (c, age) in chunks.iter().zip(ages) {
                let (_, rot, _) = c.transform.to_scale_rotation_translation();
                let want = Quat::from_rotation_z(facing + 0.25 * age);
                assert!(rot.angle_between(want) < 1e-3, "at {age} s: {rot:?}, not {want:?}");
            }
        }
    }

    /// A linked particle's piece runs its cell past the next particle, as
    /// the client draws it (`batch6_ribbon_sizes`, at a metre's gap: 0.93,
    /// 0.87, 0.82, 0.77, 0.69 and 0.63 at sizes 0.15 to 1.2 m), where the
    /// next piece starts its own.
    #[test]
    fn a_ribbon_s_cell_runs_half_a_particle_past_the_next() {
        for (size, want) in
            [(0.15, 0.93), (0.3, 0.87), (0.45, 0.82), (0.6, 0.77), (0.9, 0.69), (1.2, 0.63)]
        {
            let got = reach(1.0, 2.0 * size);
            assert!((got - want).abs() < 0.01, "{size}: {got}");
        }
        assert_eq!(reach(0.0, 0.0), 1.0);
        let points = [
            (Vec3::ZERO, 1.2, [1.0; 4]),
            (Vec3::new(1.0, 0.0, 0.0), 1.2, [1.0; 4]),
            (Vec3::new(2.0, 0.0, 0.0), 1.2, [1.0; 4]),
        ];
        let cells = [(Vec2::new(0.0, 0.5), Vec2::new(0.5, 1.0)); 3];
        let v = strip(&points, Some(&cells), Vec3::new(0.0, 0.0, 10.0));
        assert_eq!(v.len(), 12);
        // (Each piece: its older particle at the cell's start, the next
        // 0.77 of the way along it.)
        for piece in v.chunks(6) {
            assert_eq!(piece[0].uv, [0.0, 0.5]);
            assert!((piece[2].uv[1] - (0.5 + 0.5 * 0.769)).abs() < 1e-3, "{:?}", piece[2].uv);
        }
    }

    /// An inheriting emitter whose node an animation scales to 0 for a
    /// frame (a scale key of 0) keeps its particles finite: they are not
    /// moved back by the inverse of a flat place, nor given its gravity.
    #[test]
    fn an_inheriting_emitter_scaled_to_nothing_keeps_its_particles_finite() {
        for flags in [0x100, 0x40, 0x140] {
            let mut m = fountain_with(
                "Normal",
                &[("lifeexp", 5.0), ("velocity", 1.0), ("birthrate", 20.0), ("mass", 1.0)],
            );
            let NodeKind::Emitter(em) = &mut m.nodes[1].kind else { unreachable!() };
            em.flags = flags;
            let rest = crate::rest_pose(&m);
            let mut flat = rest.clone();
            flat[1] = Mat4::from_scale(Vec3::ZERO);
            let mut p = Particles::new(&m);
            for _ in 0..5 {
                p.update(&m, None, 0.0, 0.1, &rest, Mat4::IDENTITY);
            }
            p.stop();
            let mut sample = p.clone();
            p.update(&m, None, 0.0, 0.1, &flat, Mat4::IDENTITY);
            sample.update_sampled(&m, None, 0.0, 0.1, &flat, Mat4::IDENTITY, 1);
            let eye = Mat4::look_at_rh(Vec3::new(0.0, -5.0, 1.0), Vec3::ZERO, Vec3::Z);
            // A zero scale collapses the quads, even if the last
            // invertible pose was visible.
            let draw = |p: &Particles| p.batches(&m, None, 0.0, &flat, Mat4::IDENTITY, eye);
            assert_eq!(draw(&sample), draw(&p));
            p.update(&m, None, 0.0, 0.1, &rest, Mat4::IDENTITY);
            let b = p.batches(&m, None, 0.0, &rest, Mat4::IDENTITY, eye);
            assert!(!b.is_empty() && !b[0].vertices.is_empty(), "{flags:#x}: particles drawn");
            for v in b.iter().flat_map(|b| &b.vertices) {
                assert!(v.pos.iter().all(|c| c.is_finite()), "{flags:#x}: {:?}", v.pos);
            }
        }
    }

    #[test]
    fn zero_scaled_emitters_never_panic_or_emit_nan_chunks() {
        let chunky = Emitter {
            update: "Fountain".into(),
            render: "Normal".into(),
            chunk: Some("mgchunk".into()),
            ..Default::default()
        };
        let m = emitter(chunky, &[("birthrate", 4.0), ("lifeexp", 10.0), ("velocity", 0.25)]);
        let pose = crate::rest_pose(&m);
        let mut empty = Particles::new(&m);
        // No particles yet: skipped cleanly even under degenerate scale.
        assert!(empty.chunks(&m, None, 0.0, &pose, Mat4::from_scale(Vec3::ZERO)).is_empty());
        for _ in 0..10 {
            empty.update(&m, None, 0.0, 0.1, &pose, Mat4::IDENTITY);
        }
        assert!(!empty.emitters[0].particles.is_empty());
        for deg in [Mat4::from_scale(Vec3::ZERO), Mat4::from_scale(Vec3::new(1.0, 0.0, 1.0))] {
            let chunks = empty.chunks(&m, None, 0.0, &pose, deg);
            assert!(!chunks.is_empty());
            for ch in chunks {
                assert!(ch.transform.is_finite(), "{:?}", ch.transform);
            }
        }
    }
}
