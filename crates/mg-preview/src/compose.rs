//! A preview's models on the GPU, posed: the base plays an animation (its
//! own or its supermodels'), attached parts follow their nodes, and
//! animated parts (skinned robes and cloaks, wings, tails) play the same
//! animation on their own nodes.
//!
//! Posing goes in two steps, one rule for both: [`Composed::sample`] makes
//! a [`Pose`] (the base's nodes and the animated parts', as an animation
//! has them at a time), and [`Composed::instances_posed`] draws it, the
//! parts bound to the skeleton and those hung from a node following the
//! base's. Between the two a pose may be blended into another
//! ([`Composed::blend`]: an object going from one animation into the next
//! over its `transtime`, as [`crate::play::Player`] says).
//! [`Composed::instances`] is the two at once.
//!
//! An object playing what a [`crate::play::Player`] says, each frame:
//!
//! ```no_run
//! use mg_preview::compose::{Composed, Pose};
//! use mg_preview::play::{Heard, Player};
//!
//! /// One object's playback, and the poses it was drawn in.
//! #[derive(Default)]
//! struct Object {
//!     player: Player,
//!     /// The pose drawn last, and the one a blend runs from.
//!     drawn: Option<Pose>,
//!     from: Option<Pose>,
//!     changes: u64,
//! }
//!
//! fn frame(
//!     c: &Composed,
//!     o: &mut Object,
//!     dt: f32,
//!     at: glam::Mat4,
//!     heard: &mut Vec<Heard>,
//! ) -> Vec<mg_render::Instance> {
//!     o.player.step(dt, &|name| c.animation(name), heard);
//!     // (What plays changed: the blend runs from the pose drawn last; with
//!     // none drawn yet, there is none.)
//!     if o.player.changes() != o.changes {
//!         o.changes = o.player.changes();
//!         o.from = o.drawn.take();
//!     }
//!     let (asked, t) = (o.player.animation().or(c.idle.as_deref()), o.player.time());
//!     let to = c.sample(asked, t);
//!     let pose = match (o.player.blend_weight(), &o.from) {
//!         (Some(f), Some(from)) => c.blend(from, &to, f),
//!         _ => to,
//!     };
//!     let instances = c.instances_posed(&pose, asked, t, at);
//!     o.drawn = Some(pose);
//!     instances
//! }
//! ```

use std::collections::HashMap;
use std::sync::Arc;

use glam::{Mat4, Vec3};
use mg_mdl::{Animation, Model};
use mg_render::anim::Local;
use mg_render::dangly::Dangly;
use mg_render::{Gpu, GpuModel, Instance, MeshState, PointLight, anim};

use crate::{Preview, PreviewLight};

#[derive(Debug)]
struct Placed {
    gpu: Arc<GpuModel>,
    /// The base's node it hangs from.
    attach: Option<usize>,
    scale: f32,
    /// Its own visual transform within where it hangs (`Part::local`).
    local: Mat4,
    textures: Option<Arc<HashMap<String, String>>>,
    replaced: Option<Arc<HashMap<String, String>>>,
    colors: Option<[u8; 10]>,
    env_map: Option<String>,
    env_map_default: bool,
    material_values: Option<Arc<[mg_image::mtr::MaterialValue]>>,
    animated: bool,
    /// A body part whose skins are bound to the base's skeleton: its
    /// nodes from here on stand for the base's, posed as the base is
    /// ([`on_skeleton`]).
    skeleton: Option<Skeleton>,
    /// Its own animations and its supermodels' (animated parts), each at
    /// the scale it plays at through the chain of supermodels
    /// ([`anim::animations_scaled`]).
    anims: Vec<(String, Arc<Model>, f32)>,
    /// An item held in a hand (a weapon, a shield, a torch): its emitters
    /// stand as its `equip` animation leaves them ([`Composed::emitting`]).
    held: bool,
    /// Its animations bound to its nodes, each once ([`Placed::bound`]).
    bindings: Bindings,
    /// Its dangly meshes at rest, made once: each object's
    /// [`Swing`] starts from a copy.
    dangly: Dangly,
}

/// A model's animations bound to its nodes ([`anim::Binding`]), each made
/// once and kept: binding again at each call was 70% of a body's posing
/// (the animated objects proposal's M0). Keyed by the animation (one of
/// [`Placed::anims`]' models', kept loaded beside it) and the scale of a
/// worn part's wearer (none: the model's own, through its chain).
#[derive(Debug, Default)]
struct Bindings(std::sync::RwLock<HashMap<BindingKey, Arc<anim::Binding>>>);

/// An animation's address and a wearer's scale's bits ([`Bindings`]).
type BindingKey = (usize, Option<u32>);

impl Bindings {
    fn get(&self, key: BindingKey, make: impl FnOnce() -> anim::Binding) -> Arc<anim::Binding> {
        let read = self.0.read().unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(b) = read.get(&key) {
            return b.clone();
        }
        drop(read);
        let made = Arc::new(make());
        let mut write = self.0.write().unwrap_or_else(std::sync::PoisonError::into_inner);
        write.entry(key).or_insert(made).clone()
    }
}

impl Placed {
    /// Where it is drawn within the base's model when it hangs at `at`:
    /// there, in its own visual transform, at its scale. And where its
    /// skin's bones are worked out from (without its own transform: a
    /// skin bound to the base's skeleton follows the skeleton, and is
    /// carried by the transform as a whole).
    fn hung(&self, at: Mat4) -> (Mat4, Mat4) {
        let scale = Mat4::from_scale(Vec3::splat(self.scale));
        (at * self.local * scale, at * scale)
    }

    /// One of its animations (its own or a supermodel's), by name.
    fn animation(&self, name: &str) -> Option<&Animation> {
        let owner = self.anims.iter().find(|(n, ..)| n.eq_ignore_ascii_case(name))?;
        owner.1.animation(name)
    }

    /// The scale `a` (one of [`Placed::animation`]'s) plays its positions
    /// at: through the chain of supermodels, each link's but the owner's
    /// (the client's: `batch6_supermodel_chain`); 1 for its own.
    fn chain_scale(&self, a: &Animation) -> f32 {
        let owns = |m: &Model| m.animations.iter().any(|b| std::ptr::eq(a, b));
        self.anims.iter().find(|(_, m, _)| owns(m)).map_or(1.0, |(.., s)| *s)
    }

    /// Its model's pose playing `a` (one of [`Placed::animation`]'s) at
    /// `t`, at the scale of [`Placed::chain_scale`].
    fn pose(&self, a: &Animation, t: f32) -> Vec<Mat4> {
        anim::compose(&self.gpu.model, &self.locals(&[(a, None)], t))
    }

    /// Its nodes playing `a` (none: at rest) with `over` played over it
    /// (an overlay, [`crate::Preview::overlay`]), each one of
    /// [`Placed::animation`]'s, at the scale of [`Placed::chain_scale`].
    fn nodes_over(&self, a: Option<&Animation>, over: Option<&Animation>, t: f32) -> Nodes {
        if a.is_none() && over.is_none() {
            return Nodes::rest(&self.gpu);
        }
        let layers: Vec<_> = a.into_iter().chain(over).map(|l| (l, None)).collect();
        Nodes::of(&self.gpu.model, self.locals(&layers, t))
    }

    /// `a` (one of [`Placed::animation`]'s) bound to its nodes, kept
    /// ([`Bindings`]): `worn`, played on the bones of a wearer of that
    /// scale ([`anim::Binding::worn`]), else at the scale of
    /// [`Placed::chain_scale`] ([`anim::Binding::scaled`]).
    fn bound(&self, a: &Animation, worn: Option<f32>) -> Arc<anim::Binding> {
        let key = (std::ptr::from_ref(a) as usize, worn.map(f32::to_bits));
        let model = &self.gpu.model;
        self.bindings.get(key, || match worn {
            Some(s) => anim::Binding::worn(model, a, s),
            None => anim::Binding::scaled(model, a, self.chain_scale(a)),
        })
    }

    /// Its nodes relative to their parents playing `layers` together at
    /// `t` (each with its wearer's scale, as [`Placed::bound`]), the
    /// bindings kept.
    fn locals(&self, layers: &[(&Animation, Option<f32>)], t: f32) -> Vec<Local> {
        let bound: Vec<_> = layers.iter().map(|&(a, worn)| self.bound(a, worn)).collect();
        let layers: Vec<(&Animation, &anim::Binding)> =
            layers.iter().map(|(a, _)| *a).zip(bound.iter().map(|b| &**b)).collect();
        anim::Playing::new(&self.gpu.model, &layers, t).locals(&self.gpu.model)
    }

    /// The scale a part worn on it plays `a` (one of its
    /// [`Placed::animation`]'s; none: one of the part's own) at: as it
    /// moves this model's bones, its own `setanimationscale` for its own
    /// animation, else the chain's.
    fn worn_scale(&self, a: Option<&Animation>) -> f32 {
        let own = |a: &Animation| self.gpu.model.animations.iter().any(|b| std::ptr::eq(a, b));
        match a {
            Some(a) if !own(a) => self.chain_scale(a),
            _ => self.gpu.model.animation_scale,
        }
    }

    /// A body part bound to the skeleton ([`Placed::skeleton`]), posed:
    /// its own nodes at rest, and its stand-ins where the base's nodes are
    /// at `base_pose`, in the part's space (`hung`: where it hangs, at its
    /// scale). `None` for any other part.
    fn skeleton_pose(&self, base_pose: &[Mat4], hung: Mat4) -> Option<Vec<Mat4>> {
        let skeleton = self.skeleton.as_ref()?;
        let back = hung.inverse();
        let rest = &self.gpu.rest;
        let mut pose = rest[..skeleton.from.min(rest.len())].to_vec();
        let at = |&n: &usize| back * base_pose.get(n).copied().unwrap_or(Mat4::IDENTITY);
        pose.extend(skeleton.nodes.iter().map(at));
        Some(pose)
    }
}

/// One model's nodes as an animation has them at a moment.
#[derive(Debug, Clone, Default)]
struct Nodes {
    /// Each node's transform relative to its parent: what a blend works
    /// on. `None`: the model's rest.
    locals: Option<Arc<Vec<Local>>>,
    /// Each node's transform in the model's space: what is drawn.
    nodes: Arc<Vec<Mat4>>,
}

impl Nodes {
    fn of(model: &Model, locals: Vec<Local>) -> Nodes {
        let nodes = Arc::new(anim::compose(model, &locals));
        Nodes { locals: Some(Arc::new(locals)), nodes }
    }

    fn rest(gpu: &GpuModel) -> Nodes {
        Nodes { locals: None, nodes: Arc::new(gpu.rest.clone()) }
    }

    /// `f` of the way from `from` to `to` (0 to 1), node by node relative
    /// to their parents, then composed. A side of another model's count of
    /// nodes (a look changed under it) is not blended from: `to` is taken.
    fn blend(model: &Model, from: Option<&Nodes>, to: Option<&Nodes>, f: f32) -> Option<Nodes> {
        let to = to.cloned();
        let rest = || Arc::new(anim::rest_locals(model));
        let locals = |n: Option<&Nodes>| n.and_then(|n| n.locals.clone()).unwrap_or_else(rest);
        let (a, b) = (locals(from), locals(to.as_ref()));
        let count = model.nodes.len();
        if a.len() != count || b.len() != count {
            return to;
        }
        Some(Nodes::of(model, anim::blend(&a, &b, f)))
    }
}

/// How a preview stands at a moment: its base's nodes and its animated
/// parts' (robes and cloaks, wings, tails), as [`Composed::sample`] has
/// them in an animation at a time, or as [`Composed::blend`] has them
/// between two. The parts bound to the base's skeleton and those hung from
/// its nodes are not in it: [`Composed::instances_posed`] poses them from
/// the base's nodes. A pose belongs to the [`Composed`] that made it; with
/// another's, what does not fit is drawn at rest.
#[derive(Debug, Clone, Default)]
pub struct Pose {
    base: Nodes,
    /// Each part's own, in the order of [`Composed`]'s parts: `None` for a
    /// part at rest, or posed from the base's nodes.
    parts: Vec<Option<Nodes>>,
}

impl Pose {
    /// The base model's nodes, in its space (empty for `Pose::default()`):
    /// where its hooks are (`head`, `impact`, `rhand`...), for what hangs
    /// from them.
    pub fn base(&self) -> &[Mat4] {
        &self.base.nodes
    }
}

/// How an object's dangly meshes (hair, capes, robes' panels, tails)
/// swing: their vertices' places and speeds in the world, for each of
/// its [`Composed`]'s models. Held by the caller beside the object's
/// playback, where its time is kept (`mg_area::Live`, a preview's view),
/// and stepped with it ([`Composed::swing`]); drawn by
/// [`Composed::instances_swung`]. A new swing, or one at rest, draws
/// every mesh as its model has it: what [`Composed::instances_posed`]
/// draws.
#[derive(Debug, Clone, Default)]
pub struct Swing {
    /// The [`Composed`] it is of (its address): made anew for another.
    of: usize,
    /// Its models' (the base's, then each part's), empty where a model
    /// has no dangly mesh.
    models: Vec<Dangly>,
}

impl Swing {
    /// Whether any vertex is off its place on its mesh, or moving.
    pub fn swung(&self) -> bool {
        self.models.iter().any(Dangly::swung)
    }

    /// Forgets the swing: from the next step every vertex starts on its
    /// mesh, still (an object out of sight, or moved far at once).
    pub fn settle(&mut self) {
        self.models.iter_mut().for_each(Dangly::settle);
    }

    /// The largest distance of a vertex from its place on its mesh,
    /// metres, as last stepped.
    pub fn max_offset(&self) -> f32 {
        self.models.iter().map(Dangly::last_offset).fold(0.0, f32::max)
    }
}

/// The animations a creature stands in.
const STANDING: [&str; 2] = ["pause1", "cpause1"];

/// The animation a model plays when `asked` is asked of it (`find` looks a
/// name up in the model and its supermodels). A standing idle missing
/// falls back to the other: a model whose appearance says full-body
/// (`pause1`) may have a creature's animations (`cpause1`). Any other
/// missing (a placeable's `default`), none: the model shows its rest pose.
/// A corpse placeable of CEP's (`plc_orc2`) has no animations, and its
/// supermodels are a creature's: their `pause1` stood it up in the area,
/// where its rest pose lies dead.
fn playing<'a>(asked: &str, find: impl Fn(&str) -> Option<&'a Animation>) -> Option<&'a Animation> {
    find(asked).or_else(|| {
        let standing = STANDING.iter().any(|s| s.eq_ignore_ascii_case(asked));
        standing.then(|| STANDING.iter().find_map(|s| find(s))).flatten()
    })
}

/// Whether `a` keys its model's meshes: their alpha or self-illumination,
/// or their vertices (an animated mesh).
fn keys_meshes(a: &Animation) -> bool {
    a.nodes.iter().any(|n| {
        n.anim_mesh.is_some()
            || n.controllers.iter().any(|k| matches!(k.name.as_str(), "alpha" | "selfillumcolor"))
    })
}

/// Whether every controller in `a` is constant over time and there is no anim-mesh morph.
fn animation_is_static(a: &Animation) -> bool {
    a.nodes.iter().all(|n| {
        n.anim_mesh.is_none()
            && n.controllers.iter().all(|c| {
                c.columns == 0
                    || c.times.len() <= 1
                    || c.values.chunks_exact(c.columns).all(|row| row == c.row(0))
            })
    })
}

/// A preview ready to draw.
#[derive(Debug)]
pub struct Composed {
    base: Placed,
    parts: Vec<Placed>,
    /// The animation the preview stands in.
    pub idle: Option<String>,
    /// The animation the base plays over whichever it plays
    /// ([`crate::Preview::overlay`]: a torch-bearer's raised arm).
    overlay: Option<String>,
    /// The light of its appearance (placeables.2da `LightColor`).
    pub lights: Vec<PreviewLight>,
    /// The light nodes of its models (the base's and the parts'), in the
    /// base's space as it stands in its idle animation: a builder's lamp,
    /// a held torch. The client lights an area with them as with any
    /// other light, whatever the placeable's **Illuminated** says (read
    /// from the client: `model_light_uniforms` in `client_render.rs`).
    lamps: Vec<anim::Lamp>,
    /// How many of [`Composed::lamps`] are the base model's (the first).
    base_lamps: usize,
    /// Whether the idle animation has no animated keys so `idle_pose` can be
    /// computed once and shared across frames and objects.
    idle_static: bool,
    idle_pose: std::sync::OnceLock<Nodes>,
    /// How it stands at its idle's start, its parts too, made once: what
    /// an object holding still is drawn in (a view that does not animate,
    /// a static placeable, one out of sight: `mg_area::View::sight`).
    start_pose: std::sync::OnceLock<Pose>,
    /// Its idle animation keys the base's meshes (their alpha or
    /// self-illumination, or their vertices): played with the pose.
    idle_keys_meshes: bool,
    /// The object's animations replaced ([`Preview::animation_replace`]).
    animation_replace: Vec<(String, String)>,
    /// Which of its models have particle emitters ([`Emitting::source`]),
    /// found once: most have none, and an area full of creatures asks
    /// every frame.
    emitting: Vec<usize>,
    /// Whether any of its models has a dangly mesh that swings, found
    /// once ([`Composed::swings`]).
    swings: bool,
    /// Models named by the preview that could not be loaded.
    pub missing: Vec<String>,
    /// Posing it failed once: it is drawn no more (rather than fail again
    /// every frame).
    failed: std::sync::atomic::AtomicBool,
}

fn place(
    gpu: &Gpu,
    part: &crate::Part,
    base: Option<&Model>,
    load: &dyn Fn(&str) -> Option<Arc<Model>>,
) -> Option<Placed> {
    // (A model that is read and then breaks what builds it is shown as a
    // missing one: the toolset carries on.)
    mg_render::guard::guarded(&part.model, || place_unguarded(gpu, part, base, load)).flatten()
}

fn place_unguarded(
    gpu: &Gpu,
    part: &crate::Part,
    base: Option<&Model>,
    load: &dyn Fn(&str) -> Option<Arc<Model>>,
) -> Option<Placed> {
    let mut model = load(&part.model)?;
    // A part hung from a node and not animated (a body part, a held
    // item) is drawn rigid by the game, and a mesh in it that is a skin
    // has no skeleton to follow there, save a body part's skin bound to
    // the body's skeleton. A body part is one of the body's, whatever its
    // node is called: capart.2da may hang them from any (a builder's
    // FFXIV skeleton's `j_sebo_a`), and the client draws a bound skin
    // there as on `torso_g` (`reading_custom_skeleton_body`). (An item
    // hung from one of the skeleton's `*_g` part nodes, a helmet on
    // `head_g`, is taken as it was: the client's way with a helmet's skin
    // is not read.)
    let mut skeleton = None;
    if let Some((node, base)) = part.attach.as_deref().zip(base).filter(|_| !part.animated) {
        let body_part = (!part.item || node.ends_with("_g")).then_some(base);
        model = crate::text_skin::bound(model, part, base);
        model = without_skins(model, body_part);
        if let Some((on, at)) = body_part.and_then(|base| on_skeleton(&model, base)) {
            (model, skeleton) = (on, Some(at));
        }
    }
    let attach = part
        .attach
        .as_deref()
        .and_then(|name| base?.nodes.iter().position(|n| n.name.eq_ignore_ascii_case(name)));
    // (A held item's own: a whip's lash posed by them, `held_pose`.)
    let held = part.item
        && part.attach.as_deref().is_some_and(|n| HANDS.iter().any(|h| h.eq_ignore_ascii_case(n)));
    let anims = if part.animated || base.is_none() || held {
        anim::animations_scaled(&model, load)
    } else {
        Vec::new()
    };
    let gpu = Arc::new(GpuModel::new(gpu, model));
    Some(Placed {
        dangly: Dangly::new(&gpu),
        gpu,
        attach,
        scale: part.scale,
        local: part.local.unwrap_or(Mat4::IDENTITY),
        textures: (!part.textures.is_empty())
            .then(|| Arc::new(part.textures.iter().map(|(a, b)| (a.clone(), b.clone())).collect())),
        replaced: (!part.replaced.is_empty())
            .then(|| Arc::new(part.replaced.iter().map(|(a, b)| (a.clone(), b.clone())).collect())),
        colors: part.colors,
        env_map: part.env_map.clone(),
        env_map_default: part.env_map_default,
        material_values: (!part.material_values.is_empty())
            .then(|| Arc::from(part.material_values.as_slice())),
        animated: part.animated,
        skeleton,
        anims,
        bindings: Bindings::default(),
        held,
    })
}

/// The nodes a creature holds its items at: its weapons, its shield (on
/// its forearm), a torch.
const HANDS: [&str; 3] = ["rhand", "lhand", "lforearm"];

/// Whether a model has particle emitters.
fn has_emitters(m: &Model) -> bool {
    m.nodes.iter().any(|n| matches!(n.kind, mg_mdl::NodeKind::Emitter(_)))
}

/// One of a preview's models that has particle emitters, as it stands
/// ([`Composed::emitting`]): what a particle simulation is given.
#[derive(Debug)]
pub struct Emitting<'a> {
    /// Which of the preview's models: 0 the base, then each part (in
    /// [`crate::Preview::parts`]' order, those that hang) from 1. The
    /// same model from frame to frame: what its simulation is kept by.
    pub source: usize,
    pub model: &'a Model,
    /// The animation that keys its emitters (`None`: they are as the
    /// model has them).
    pub animation: Option<&'a Animation>,
    /// The time in it its keys stand at, whatever the clock (a held
    /// item's, as its `equip` ends); `None`: the clock's.
    pub held_at: Option<f32>,
    /// Its nodes.
    pub pose: Vec<Mat4>,
    /// Where it is in the preview's space.
    pub transform: Mat4,
}

/// A part hung from a node, with the skin meshes the game does not draw
/// there not drawn (the model itself if it has none such). Seen in the
/// client (`docs/findings.md`, "A skin mesh in a body part or a held
/// item"): a body part's skin whose bones are the skeleton's, no nodes of
/// the part, is drawn where the model is text (on the skeleton:
/// [`crate::text_skin`]); a compiled
/// one is drawn on the skeleton ([`bound_to_skeleton`]), whether compiled
/// against it or weighted to the part's own nodes, and not where its
/// bones are no nodes of either; a text skin weighted to the part's own
/// nodes is not drawn (`batch10_own_part_skin`). A held item's skin
/// weighted to the item's own nodes is drawn, text or compiled, posed by
/// them (a bow's string, a whip's lash: `batch10_held_skin`), and one
/// weighted to nodes it has not (the skeleton's) is not.
/// (`body_part`: the skeleton, where it hangs from one of its part nodes.)
fn without_skins(model: Arc<Model>, body_part: Option<&Model>) -> Arc<Model> {
    let hidden = |n: &mg_mdl::Node| {
        n.mesh().is_some_and(|m| match &m.extra {
            mg_mdl::MeshExtra::Skin(s) => {
                // (Text: no bind pose is stored.)
                let text = s.bones.is_empty() && s.inverse_bind.is_empty();
                let bound = body_part.is_some_and(|base| bound_to_skeleton(s, base));
                // (A held item's weighted to nodes of its own: a bow's
                // string, a whip's lash.)
                let own = body_part.is_none() && own_nodes(s, &model);
                m.render && !(body_part.is_some() && text) && !bound && !own
            }
            _ => false,
        })
    };
    if !model.nodes.iter().any(hidden) {
        return model;
    }
    let mut rigid = (*model).clone();
    for n in rigid.nodes.iter_mut().filter(|n| hidden(n)) {
        if let mg_mdl::NodeKind::Mesh(m) = &mut n.kind {
            m.render = false;
        }
    }
    Arc::new(rigid)
}

/// Whether `skin`'s bones are all nodes of `model`, its own (text: the
/// names its weights give that it has; compiled: its node numbers, each
/// with its bind pose), and it has one.
fn own_nodes(skin: &mg_mdl::Skin, model: &Model) -> bool {
    let text = skin.inverse_bind.is_empty();
    !skin.bones.is_empty()
        && skin
            .bones
            .iter()
            .all(|&b| b < model.nodes.len() && (text || b < skin.inverse_bind.len()))
}

/// Whether a compiled body part's skin is drawn on the skeleton it hangs
/// from: its bones, numbers of nodes, are the skeleton's nodes of those
/// numbers (in a depth-first walk of its tree), and their bind poses its
/// own entries of them. Beamdog's HD bodies are compiled against the
/// skeleton so (`pmh0_neck001`: bones 4, 5 and 2 of `pmh0`, `neck_g`,
/// `head_g` and `torso_g`, its bind pose one entry per node of the
/// skeleton; nwn-mdl-spec MDL-SKIN-011 and -012). A skin compiled against
/// its own part, weighted to the part's nodes, is posed the same way by
/// the client, so out of place: its bones' numbers taken for the
/// skeleton's nodes' (`pmh0`'s 0 the creature's root at its feet, 1
/// `rootdummy`), with the part's own bind poses (`batch10_own_part_skin`).
fn bound_to_skeleton(skin: &mg_mdl::Skin, skeleton: &Model) -> bool {
    let nodes = skeleton.nodes.len();
    !skin.bones.is_empty() && skin.bones.iter().all(|&b| b < nodes && b < skin.inverse_bind.len())
}

/// Where a body part's stand-ins for the skeleton's nodes start, and the
/// base's node each stands for.
#[derive(Debug)]
struct Skeleton {
    from: usize,
    nodes: Vec<usize>,
}

/// A body part whose skins are bound to the skeleton ([`bound_to_skeleton`])
/// as the renderer can draw it: the skeleton's nodes put after its own (as
/// dummies, which [`Composed::instances`] poses as the base's), and its
/// skins' bones and bind poses moved onto them. `None` for a part with no
/// such skin.
fn on_skeleton(model: &Model, skeleton: &Model) -> Option<(Arc<Model>, Skeleton)> {
    let bound = |n: &mg_mdl::Node| {
        n.mesh().is_some_and(|m| match &m.extra {
            mg_mdl::MeshExtra::Skin(s) => m.render && bound_to_skeleton(s, skeleton),
            _ => false,
        })
    };
    if !model.nodes.iter().any(bound) {
        return None;
    }
    let from = model.nodes.len();
    // A compiled skin's bone is the skeleton's node at that place in a
    // depth-first walk of its tree (nwn-mdl-spec MDL-SKIN-011: not its part
    // number, which a skeleton on a supermodel takes from that one's).
    let nodes = skeleton.tree_order();
    let mut on = model.clone();
    for (n, was) in on.nodes.iter_mut().zip(&model.nodes) {
        if !bound(was) {
            continue;
        }
        if let mg_mdl::NodeKind::Mesh(m) = &mut n.kind
            && let mg_mdl::MeshExtra::Skin(s) = &mut m.extra
        {
            s.bones.iter_mut().for_each(|b| *b += from);
            let mut binds = vec![([0.0, 0.0, 0.0, 1.0], [0.0; 3]); from];
            binds.append(&mut s.inverse_bind);
            // (One entry a node, the stand-ins' too: a skin of the part's
            // own nodes has the part's count of them, not the skeleton's.)
            binds.resize(from + nodes.len(), ([0.0, 0.0, 0.0, 1.0], [0.0; 3]));
            s.inverse_bind = binds;
        }
    }
    let stand_in = |&i: &usize| mg_mdl::Node::new(&skeleton.nodes[i].name, mg_mdl::NodeKind::Dummy);
    on.nodes.extend(nodes.iter().map(stand_in));
    Some((Arc::new(on), Skeleton { from, nodes }))
}

impl Composed {
    /// The models it draws: the base, then the parts.
    pub fn models(&self) -> impl Iterator<Item = &Arc<GpuModel>> {
        std::iter::once(&self.base.gpu).chain(self.parts.iter().map(|p| &p.gpu))
    }

    /// Loads the preview's models (`load` finds a model and its
    /// supermodels by name); `None` without a base model.
    pub fn new(
        gpu: &Gpu,
        preview: &Preview,
        load: &dyn Fn(&str) -> Option<Arc<Model>>,
    ) -> Option<Composed> {
        let base = place(gpu, &preview.base, None, load)?;
        let base_model = base.gpu.model.clone();
        let mut missing = Vec::new();
        // A part hangs from a node of the base: where the base has no such
        // node (a phenotype with another body: a bariaur's has no pelvis
        // or legs), the game draws no part.
        let hangs = |p: &&crate::Part| {
            p.attach.as_deref().is_none_or(|name| {
                base_model.nodes.iter().any(|n| n.name.eq_ignore_ascii_case(name))
            })
        };
        let parts = preview
            .parts
            .iter()
            .filter(hangs)
            .filter_map(|p| {
                let placed = place(gpu, p, Some(&base_model), load);
                if placed.is_none() {
                    missing.push(p.model.clone());
                }
                placed
            })
            .collect();
        let mut c = Composed {
            base,
            parts,
            idle: preview.idle.clone(),
            animation_replace: preview.animation_replace.clone(),
            overlay: preview.overlay.clone(),
            lights: preview.lights.clone(),
            lamps: Vec::new(),
            base_lamps: 0,
            idle_static: false,
            start_pose: std::sync::OnceLock::new(),
            idle_pose: std::sync::OnceLock::new(),
            idle_keys_meshes: false,
            emitting: Vec::new(),
            swings: false,
            missing,
            failed: Default::default(),
        };
        // (Once: where they are as it stands, not as each frame poses it.)
        let name = c.base.gpu.model.name.clone();
        c.lamps = mg_render::guard::guarded(&name, || c.lamps_standing()).unwrap_or_default();
        let effects = &preview.effect_lights;
        let effect_lamps = mg_render::guard::guarded(&name, || c.effect_lamps(effects, load));
        let effect_lamps = effect_lamps.unwrap_or_default();
        let base_model = &*c.base.gpu.model;
        c.base_lamps = base_model
            .nodes
            .iter()
            .filter(|n| matches!(n.kind, mg_mdl::NodeKind::Light(_)))
            .count()
            .min(c.lamps.len());
        c.lamps.extend(effect_lamps);
        let models = std::iter::once(&c.base).chain(&c.parts);
        c.emitting = (models.enumerate())
            .filter(|(_, p)| has_emitters(&p.gpu.model))
            .map(|(i, _)| i)
            .collect();
        let idle = c.idle.as_deref().and_then(|a| playing(a, |n| c.base.animation(n)));
        c.idle_static =
            idle.is_none_or(animation_is_static) && c.overlay().is_none_or(animation_is_static);
        c.idle_keys_meshes = idle.is_some_and(keys_meshes);
        let swings = c.placed_models().any(|p| !p.dangly.is_empty());
        c.swings = swings;
        Some(c)
    }

    /// The light nodes of its models as it stands at the start of its idle
    /// animation, in the base's space ([`Composed::lamps`]).
    fn lamps_standing(&self) -> Vec<anim::Lamp> {
        let has_light =
            |m: &Model| m.nodes.iter().any(|n| matches!(n.kind, mg_mdl::NodeKind::Light(_)));
        let base_model = &*self.base.gpu.model;
        if !has_light(base_model) && !self.parts.iter().any(|p| has_light(&p.gpu.model)) {
            return Vec::new();
        }
        let (idle, base_pose) = self.base_posed(self.idle.as_deref(), 0.0);
        let mut lamps = anim::lamps_layers(base_model, idle.as_slice(), 0.0, &base_pose);
        for p in &self.parts {
            if !has_light(&p.gpu.model) {
                continue;
            }
            let at = p.attach.and_then(|i| base_pose.get(i).copied()).unwrap_or(Mat4::IDENTITY);
            let (hung, _) = p.hung(at);
            let own = anim::lamps_layers(&p.gpu.model, &[], 0.0, &p.gpu.rest);
            lamps.extend(
                own.into_iter().map(|l| anim::Lamp { at: hung.transform_point3(l.at), ..l }),
            );
        }
        lamps
    }

    /// The lights of its effects (`effects`, [`crate::Preview::effect_lights`]:
    /// a held item's Light property), in the base's space as it stands in
    /// its idle animation: each effect model's light nodes as its
    /// animation leaves them as it ends (`fx_light_clr`'s `Yello_20m`
    /// keys the color 1.75, 1.5, 1 and the radius from 0 up to 13.3 m),
    /// at the node it is at (a torch's, in the hand, raised: the client's
    /// light is there, `part_emitters_torch_light`), casting shadows as
    /// the effect says. An effect whose model or animation is missing gives
    /// none. A visual effect applied in an area gives its light so too
    /// (`mg_area::AreaScene::apply_effect`).
    pub fn effect_lamps(
        &self,
        effects: &[crate::EffectLight],
        load: &dyn Fn(&str) -> Option<Arc<Model>>,
    ) -> Vec<anim::Lamp> {
        if effects.is_empty() {
            return Vec::new();
        }
        let (_, base_pose) = self.base_posed(self.idle.as_deref(), 0.0);
        let mut lamps = Vec::new();
        for e in effects {
            let Some(model) = load(&e.model) else { continue };
            let Some(a) = model.animation(&e.animation) else { continue };
            let node = e.attach.as_deref().and_then(|name| {
                self.base.gpu.model.nodes.iter().position(|n| n.name.eq_ignore_ascii_case(name))
            });
            let node_at = node.and_then(|i| base_pose.get(i)).map(|m| m.w_axis.truncate());
            let at = Mat4::from_translation(node_at.unwrap_or(Vec3::ZERO) + e.offset);
            let rest = anim::compose(&model, &anim::rest_locals(&model));
            let own = anim::lamps_layers(&model, &[a], a.length, &rest);
            lamps.extend(own.into_iter().map(|l| anim::Lamp {
                at: at.transform_point3(l.at),
                shadow: e.shadows,
                ..l
            }));
        }
        lamps
    }

    /// The animation the base plays over whichever it plays
    /// ([`Composed::overlay`]), where it has one of the name.
    fn overlay(&self) -> Option<&Animation> {
        self.overlay.as_deref().and_then(|n| self.base.animation(n))
    }

    /// The base model.
    pub fn base(&self) -> &Arc<GpuModel> {
        &self.base.gpu
    }

    /// How many models hang from the base.
    pub fn part_count(&self) -> usize {
        self.parts.len()
    }

    /// The animations the base can play (its own and its supermodels').
    pub fn animations(&self) -> Vec<String> {
        self.base.anims.iter().map(|(n, ..)| n.clone()).collect()
    }

    /// Whether any of its models (the base's or a part's) has particle
    /// emitters.
    pub fn emits(&self) -> bool {
        !self.emitting.is_empty()
    }

    /// Which of its models have particle emitters ([`Emitting::source`]).
    pub fn emitting_sources(&self) -> impl Iterator<Item = usize> + '_ {
        self.emitting.iter().copied()
    }

    /// Its models with particle emitters, to simulate, as it stands in
    /// `animation` at `t`: the base's, and its parts' where they hang (an
    /// effect worn as a tail or wings, CEP's 574 `@VFX` tails: the game's
    /// effect models, all emitters; a held torch's flame). Each keyed as
    /// the client keys it (`client_render/part_emitters.rs`): the base by
    /// the animation it plays; a tail or wings by its own animation of the
    /// name, else its own `default` (none: as the model has them, so an
    /// effect's `duration` or `conjure01` keys play no part); a held item
    /// by its `equip`, as it ends; another part (a helmet) as its model
    /// has them. Empty for a
    /// preview without emitters (most).
    pub fn emitting(&self, animation: Option<&str>, t: f32) -> Vec<Emitting<'_>> {
        if self.emitting.is_empty() {
            return Vec::new();
        }
        let (base_anim, base_pose) = self.base_posed(animation, t);
        let mut out = Vec::with_capacity(self.emitting.len());
        for &source in &self.emitting {
            let Some(i) = source.checked_sub(1) else {
                out.push(Emitting {
                    source,
                    model: &self.base.gpu.model,
                    animation: base_anim,
                    held_at: None,
                    pose: base_pose.to_vec(),
                    transform: self.base.local,
                });
                continue;
            };
            let Some(p) = self.parts.get(i) else { continue };
            let at = p.attach.and_then(|i| base_pose.get(i).copied()).unwrap_or(Mat4::IDENTITY);
            let (hung, bones) = p.hung(at);
            let mut pose = self.part_pose(p, animation, base_anim, &base_pose, bones, t);
            let (keys, held_at) = if p.animated {
                let own = animation.and_then(|a| p.animation(a));
                // (An effect keyed in its `default` alone, CEP's tail 620
                // `fx_lavaspurt`, spurts in the client: one of no animation
                // of the name plays its `default`, posed by it.)
                let default = own.is_none().then(|| p.animation("default")).flatten();
                if let Some(a) = default {
                    pose = Some(p.pose(a, t));
                }
                (own.or(default), None)
            } else if p.held {
                let equip = p.gpu.model.animation("equip");
                (equip, equip.map(|a| a.length))
            } else {
                (None, None)
            };
            out.push(Emitting {
                source,
                model: &p.gpu.model,
                animation: keys,
                held_at,
                pose: pose.unwrap_or_else(|| p.gpu.rest.clone()),
                transform: hung,
            });
        }
        out
    }

    /// The light nodes of its parts (a tail's effect's, a held lamp's), as
    /// they stand in its idle animation, placed by `transform`: those of
    /// [`Composed::point_lights`] that are not the base model's.
    pub fn part_point_lights(&self, transform: Mat4) -> Vec<PointLight> {
        let parts = self.lamps.iter().skip(self.base_lamps);
        parts.filter_map(|l| l.placed(transform, &|_| None)).collect()
    }

    /// Instances at time `t` of `animation` (none: the rest pose), placed
    /// by `transform`: [`Composed::instances_posed`] of
    /// [`Composed::sample`].
    ///
    /// A model that breaks what poses it gives nothing, from then on: the
    /// failure is noted (`mg_render::guard`) and the toolset carries on.
    pub fn instances(&self, animation: Option<&str>, t: f32, transform: Mat4) -> Vec<Instance> {
        self.guarded(Vec::new(), || {
            self.posed(&self.sampled(animation, t), animation, t, transform)
        })
    }

    /// How it stands in `animation` at `t` (none, or one its base lacks
    /// and has no stand-in for: at rest): the base's nodes and its
    /// animated parts', to draw ([`Composed::instances_posed`]) or to
    /// blend ([`Composed::blend`]). The base plays its own animation of
    /// the name or its supermodels' (a standing idle missing, the other:
    /// `pause1` and `cpause1` stand in for each other), its overlay over
    /// it (a torch-bearer's raised arm); an animated part plays its own of
    /// the name, else the base's on its own nodes at the wearer's scale,
    /// else none.
    pub fn sample(&self, animation: Option<&str>, t: f32) -> Pose {
        self.guarded(Pose::default(), || self.sampled(animation, t))
    }

    /// `f` of the way (0 to 1) from the pose `from` to `to`, each node
    /// relative to its parent (positions and scales straight, turns by
    /// slerp), then composed: the base's and each animated part's. An
    /// object going into a new animation is drawn so over the new one's
    /// `transtime` ([`crate::play::Player::blend_weight`]). The engine's
    /// own curve is not measured: this one is even. A side whose model's
    /// nodes it does not fit (another look's pose, a part that was
    /// changed) is not blended from: `to`'s is taken.
    pub fn blend(&self, from: &Pose, to: &Pose, f: f32) -> Pose {
        if f >= 1.0 {
            return to.clone();
        }
        if f <= 0.0 {
            return from.clone();
        }
        let model = &self.base.gpu.model;
        let base = Nodes::blend(model, Some(&from.base), Some(&to.base), f).unwrap_or_default();
        let parts = (self.parts.iter().enumerate())
            .map(|(i, p)| {
                let (a, b) = (from.parts.get(i), to.parts.get(i));
                match (a.and_then(Option::as_ref), b.and_then(Option::as_ref)) {
                    (None, None) => None,
                    (a, b) => Nodes::blend(&p.gpu.model, a, b, f),
                }
            })
            .collect();
        Pose { base, parts }
    }

    /// The instances of `pose` (of [`Composed::sample`] or
    /// [`Composed::blend`]), placed by `transform`, drawn by the same rules
    /// as [`Composed::instances`]: the parts bound to the skeleton and
    /// those hung from the base's nodes where its nodes are, the animated
    /// parts as the pose has them. `animation` and `t` are what plays (the
    /// animation blended into, while a blend runs): its keys of the base's
    /// meshes (their alpha, self-illumination or vertices: a door's or
    /// placeable's `open` fading a part, a card lit in a `default`) are
    /// played with it.
    pub fn instances_posed(
        &self,
        pose: &Pose,
        animation: Option<&str>,
        t: f32,
        transform: Mat4,
    ) -> Vec<Instance> {
        self.guarded(Vec::new(), || self.posed(pose, animation, t, transform))
    }

    /// Whether any of its models has a dangly mesh that swings: what
    /// [`Composed::swing`] moves. Most have none.
    pub fn swings(&self) -> bool {
        self.swings
    }

    /// Moves `swing` on by `dt` seconds with the object standing in
    /// `pose` (what [`Composed::instances_swung`] draws next), in a wind
    /// of `wind` (m/s², in the model's space): each dangly mesh's
    /// vertices lag behind where its node carries them in the model, and
    /// swing back ([`mg_render::dangly`]). The object's moving through
    /// the world swings nothing, as the test strips showed in the client,
    /// where none could be told: only what moves the nodes in the model
    /// (its animations) does. A
    /// swing of another look starts anew, on its meshes. A look with no
    /// dangly mesh leaves it as it is.
    pub fn swing(&self, swing: &mut Swing, pose: &Pose, dt: f32, wind: Vec3) {
        if !self.swings() {
            return;
        }
        let me = std::ptr::from_ref(self) as usize;
        if swing.of != me || swing.models.len() != self.parts.len() + 1 {
            let models = self.placed_models().map(|p| p.dangly.clone()).collect();
            *swing = Swing { of: me, models };
        }
        self.guarded((), || {
            for (k, (p, (world, nodes))) in
                self.placed_models().zip(self.placed_in(pose, Mat4::IDENTITY)).enumerate()
            {
                let Some(d) = swing.models.get_mut(k).filter(|d| !d.is_empty()) else {
                    continue;
                };
                d.update(dt, nodes.as_deref().unwrap_or(&p.gpu.rest), world, wind);
            }
        });
    }

    /// [`Composed::instances_posed`] with the dangly meshes as `swing`
    /// has them ([`Composed::swing`], stepped with the same `pose`):
    /// those at rest, and every mesh of a swing of another look, as their
    /// models have them.
    pub fn instances_swung(
        &self,
        pose: &Pose,
        swing: &Swing,
        animation: Option<&str>,
        t: f32,
        transform: Mat4,
    ) -> Vec<Instance> {
        let mut out = self.instances_posed(pose, animation, t, transform);
        if swing.of != std::ptr::from_ref(self) as usize || out.len() != swing.models.len() {
            return out;
        }
        let to_model = transform.inverse();
        for (inst, d) in out.iter_mut().zip(&swing.models).filter(|(_, d)| d.swung()) {
            let mut state =
                (inst.state.as_deref().cloned()).unwrap_or_else(|| MeshState::new(&inst.model));
            let nodes = inst.pose.clone().unwrap_or_else(|| Arc::new(inst.model.rest.clone()));
            // (Swung in the model's space: the instance's place in it.)
            d.apply(&mut state, &nodes, to_model * inst.transform);
            inst.state = Some(Arc::new(state));
        }
        out
    }

    /// Its models placed: the base, then the parts.
    fn placed_models(&self) -> impl Iterator<Item = &Placed> {
        std::iter::once(&self.base).chain(&self.parts)
    }

    /// Where each of its models is drawn in `pose` placed by
    /// `transform` (the base's, then each part's): its transform in the
    /// world and its nodes (`None`: at rest). The one rule of
    /// [`Composed::instances_posed`] and [`Composed::swing`].
    fn placed_in(&self, pose: &Pose, transform: Mat4) -> Vec<(Mat4, Option<Arc<Vec<Mat4>>>)> {
        let base_pose = self.base_in(pose);
        let mut out = vec![(transform * self.base.local, Some(base_pose.clone()))];
        for (i, p) in self.parts.iter().enumerate() {
            let at = p.attach.and_then(|i| base_pose.get(i).copied()).unwrap_or(Mat4::IDENTITY);
            let (hung, bones) = p.hung(at);
            out.push((transform * hung, self.part_in(i, p, pose, &base_pose, bones)));
        }
        out
    }

    /// The animation its base plays when `name` is asked (`None`: its
    /// idle), its own or a supermodel's: a standing idle it lacks stood in
    /// for by the other (`pause1`, `cpause1`); `None` for one it lacks.
    /// What a [`crate::play::Player`] looks an animation's length, events
    /// and `transtime` up in.
    pub fn animation(&self, name: Option<&str>) -> Option<&Animation> {
        let name = name.or(self.idle.as_deref())?;
        playing(name, |n| self.base.animation(n))
    }

    /// The animation a playback of `name` (`None`: its idle) times itself
    /// by: its base's ([`Composed::animation`]), else, where the base has
    /// none of the name, the first animated part's that has (a creature
    /// whose base is invisible and whose body is a part: `invis_cr_030`
    /// carrying `c_cat`). What a [`crate::play::Player`] of an object is
    /// given: its loop then comes round where the part's does.
    pub fn timed_by(&self, name: Option<&str>) -> Option<&Animation> {
        self.animation(name).or_else(|| {
            let name = name.or(self.idle.as_deref())?;
            self.parts.iter().filter(|p| p.animated).find_map(|p| p.animation(name))
        })
    }

    /// The animation this look plays when `asked` is asked of it by a
    /// playback: the object's replacement of it
    /// ([`Preview::replaced_name`]), and where the look (its base, or an
    /// animated part) has none of that name but has a creature model's (`crun` for `run`: the models of
    /// creature type name theirs with a `c`), that. [`Composed::idle`] is
    /// already replaced, and is not to be given again.
    pub fn play_name<'a>(&'a self, asked: &'a str) -> std::borrow::Cow<'a, str> {
        let name = crate::replaced_name(&self.animation_replace, asked);
        if self.timed_by(Some(name)).is_none() {
            let creature = format!("c{name}");
            if self.timed_by(Some(&creature)).is_some() {
                return creature.into();
            }
        }
        name.into()
    }

    /// `make`, guarded: a model that breaks what poses it gives `failed`
    /// from then on ([`Composed::instances`]).
    fn guarded<R>(&self, failed: R, make: impl FnOnce() -> R) -> R {
        use std::sync::atomic::Ordering;
        if self.failed.load(Ordering::Relaxed) {
            return failed;
        }
        let name = &self.base.gpu.model.name;
        mg_render::guard::guarded(name, make).unwrap_or_else(|| {
            self.failed.store(true, Ordering::Relaxed);
            failed
        })
    }

    /// [`Composed::sample`], unguarded.
    fn sampled(&self, animation: Option<&str>, t: f32) -> Pose {
        // (At 0 exactly, not -0: the same pose bit for bit.)
        if t.to_bits() == 0 && animation == self.idle.as_deref() {
            return self.start_pose.get_or_init(|| self.sampled_anew(animation, t)).clone();
        }
        self.sampled_anew(animation, t)
    }

    /// A held item's own nodes where `animation` is asked at `t`: its own
    /// animation of the name, else its `default`, as the client poses one
    /// (a sling's cords gathered in the hand by its `default`, a whip's
    /// lash: `batch10_held_skin`); none (at rest) for an item with
    /// neither, or a part that is not held.
    fn held_pose(&self, p: &Placed, animation: Option<&str>, t: f32) -> Option<Nodes> {
        if !p.held {
            return None;
        }
        let own = animation.and_then(|a| p.animation(a)).or_else(|| p.animation("default"))?;
        Some(Nodes::of(&p.gpu.model, p.locals(&[(own, None)], t)))
    }

    /// [`Composed::sampled`], made anew.
    fn sampled_anew(&self, animation: Option<&str>, t: f32) -> Pose {
        let (base_anim, base) = self.base_sampled(animation, t);
        let parts =
            (self.parts.iter()).map(|p| self.part_sampled(p, animation, base_anim, t)).collect();
        Pose { base, parts }
    }

    /// The base as it stands in `animation` at `t`: the animation it
    /// plays for it (none: it has none of the name, and is at rest) and
    /// its nodes. Reuses the cached `idle_pose` when the idle animation
    /// has no animated keys.
    fn base_sampled(&self, animation: Option<&str>, t: f32) -> (Option<&Animation>, Nodes) {
        let base_anim = animation.and_then(|a| playing(a, |n| self.base.animation(n)));
        // (Its overlay over whatever it plays; at rest, none.)
        let over = animation.and(self.overlay());
        if self.idle_static && animation == self.idle.as_deref() {
            let pose = self.idle_pose.get_or_init(|| self.base.nodes_over(base_anim, over, 0.0));
            return (base_anim, pose.clone());
        }
        (base_anim, self.base.nodes_over(base_anim, over, t))
    }

    /// [`Composed::base_sampled`]'s nodes alone.
    fn base_posed(&self, animation: Option<&str>, t: f32) -> (Option<&Animation>, Arc<Vec<Mat4>>) {
        let (a, nodes) = self.base_sampled(animation, t);
        (a, nodes.nodes)
    }

    /// An animated part's own nodes where `animation` is asked at `t`, the
    /// base playing `base_anim` (none: at rest, or a part that is not
    /// animated, which is posed from the base's nodes,
    /// [`Placed::skeleton_pose`]).
    ///
    /// Animated parts play the animation on their own nodes: their own
    /// (wings, tails), also where the base has none of the name, else the
    /// base's (robe and cloak bones). A part without the one asked plays
    /// none of its own: the client stands it as the base's leaves it
    /// (`reading_wings_without_bones`, 2026-11-01).
    fn part_sampled(
        &self,
        p: &Placed,
        animation: Option<&str>,
        base_anim: Option<&Animation>,
        t: f32,
    ) -> Option<Nodes> {
        if !p.animated {
            return self.held_pose(p, animation, t);
        }
        let own = animation.and_then(|a| p.animation(a));
        // (A skeleton's animation, the base's or its supermodel's, moves
        // the part as it moves the base: at the base's scale, through its
        // chain of supermodels. The part's very own keep theirs.)
        let worn = self.base.worn_scale(base_anim);
        let model = &p.gpu.model;
        // (The base's overlay moves its bones too: a robe's sleeve follows
        // a torch-bearer's raised arm.)
        let layers: Vec<_> = match (own.or(base_anim), animation.and(self.overlay())) {
            (a, None) => vec![(a?, Some(worn))],
            (a, Some(over)) => (a.map(|a| (a, Some(worn))).into_iter())
                .chain([(over, Some(self.base.worn_scale(Some(over))))])
                .collect(),
        };
        Some(Nodes::of(model, p.locals(&layers, t)))
    }

    /// A part's nodes as it stands where `animation` is asked at `t`, the
    /// base playing `base_anim` with its nodes at `base_pose` (`bones`:
    /// where the part's skin's bones are worked out from,
    /// [`Placed::hung`]); none: as its model has them at rest. The one
    /// rule for what is drawn ([`Composed::instances`]), what is boxed and
    /// picked ([`Composed::stance`]) and what emits
    /// ([`Composed::emitting`]).
    fn part_pose(
        &self,
        p: &Placed,
        animation: Option<&str>,
        base_anim: Option<&Animation>,
        base_pose: &[Mat4],
        bones: Mat4,
        t: f32,
    ) -> Option<Vec<Mat4>> {
        if !p.animated && !p.held {
            return p.skeleton_pose(base_pose, bones);
        }
        let nodes = self.part_sampled(p, animation, base_anim, t)?;
        Some(Arc::unwrap_or_clone(nodes.nodes))
    }

    /// A part's nodes in `pose` ([`Pose::parts`], or posed from the base's
    /// nodes `base`; `bones` as [`Composed::part_pose`] takes it).
    fn part_in(
        &self,
        i: usize,
        p: &Placed,
        pose: &Pose,
        base: &[Mat4],
        bones: Mat4,
    ) -> Option<Arc<Vec<Mat4>>> {
        if !p.animated && !p.held {
            return p.skeleton_pose(base, bones).map(Arc::new);
        }
        let own = pose.parts.get(i)?.as_ref()?;
        (own.nodes.len() == p.gpu.model.nodes.len()).then(|| own.nodes.clone())
    }

    /// The base's nodes in `pose`, or at rest where they do not fit.
    fn base_in(&self, pose: &Pose) -> Arc<Vec<Mat4>> {
        if pose.base.nodes.len() == self.base.gpu.model.nodes.len() {
            pose.base.nodes.clone()
        } else {
            Arc::new(self.base.gpu.rest.clone())
        }
    }

    /// Whether `a` (the base's animation playing for `asked`) keys the
    /// base's meshes: their alpha or self-illumination, or their vertices.
    fn keys_meshes(&self, asked: Option<&str>, a: &Animation) -> bool {
        if asked.is_some() && asked == self.idle.as_deref() {
            return self.idle_keys_meshes;
        }
        keys_meshes(a)
    }

    fn posed(
        &self,
        pose: &Pose,
        animation: Option<&str>,
        t: f32,
        transform: Mat4,
    ) -> Vec<Instance> {
        let instance = |p: &Placed, transform: Mat4, pose: Option<Arc<Vec<Mat4>>>| Instance {
            pose,
            env_map: p.env_map.clone(),
            env_map_default: p.env_map_default,
            plt_colors: p.colors,
            textures: p.textures.clone(),
            replaced: p.replaced.clone(),
            material_values: p.material_values.clone(),
            ..Instance::new(p.gpu.clone(), transform)
        };
        // (The base in its own visual transform too, where it has one: a
        // placed composite item's bottom part.)
        let placed = self.placed_in(pose, transform);
        let mut out: Vec<Instance> = (self.placed_models().zip(placed))
            .map(|(p, (world, nodes))| instance(p, world, nodes))
            .collect();
        // The keys of the base's meshes in what plays (a card's
        // self-illumination keyed in a placeable's `default`, which the
        // client plays on a dynamic placeable:
        // `reading_static_placeable_default_animation`; a door's `open`).
        if animation.is_some()
            && let Some(a) = animation.and_then(|n| playing(n, |n| self.base.animation(n)))
            && self.keys_meshes(animation, a)
        {
            out[0].state = Some(Arc::new(anim::mesh_state(&self.base.gpu, a, t)));
        }
        out
    }

    /// The lights it casts, placed by `transform`: its appearance's
    /// ([`Composed::row_lights`]) and its models' light nodes.
    pub fn point_lights(&self, transform: Mat4) -> Vec<PointLight> {
        let mut lights = self.row_lights(transform);
        lights.extend(self.lamps.iter().filter_map(|l| l.placed(transform, &|_| None)));
        lights
    }

    /// [`Composed::point_lights`] as `animation` has them `t` seconds in:
    /// the base model's light nodes take its keys (their colour, radius and
    /// multiplier: a flicker keyed in a placeable's `default`, which the
    /// client plays on a dynamic placeable, `reading_static_placeable_default_animation`),
    /// where they move with the pose; the parts' as they stand.
    pub fn point_lights_at(
        &self,
        animation: Option<&str>,
        t: f32,
        transform: Mat4,
    ) -> Vec<PointLight> {
        // (Only an object whose base has light nodes looks its animation
        // up: every frame, for every object.)
        let base_anim = animation
            .filter(|_| self.base_lamps > 0)
            .and_then(|a| playing(a, |n| self.base.animation(n)));
        let Some(a) = base_anim else {
            return self.point_lights(transform);
        };
        let model = &*self.base.gpu.model;
        let (_, pose) = self.base_posed(animation, t);
        let mut lights = self.row_lights(transform);
        let base = anim::lamps_layers(model, &[a], t, &pose);
        let parts = self.lamps.iter().skip(self.base_lamps);
        lights.extend(base.iter().chain(parts).filter_map(|l| l.placed(transform, &|_| None)));
        lights
    }

    /// The light of its appearance (placeables.2da `LightColor`), placed by
    /// `transform`; none when it is not illuminated.
    pub fn row_lights(&self, transform: Mat4) -> Vec<PointLight> {
        self.lights
            .iter()
            .filter(|l| l.on)
            .map(|l| {
                PointLight::new(transform.transform_point3(l.offset), l.color, l.radius, false, 4)
                    .casting(l.shadow, l.radius, l.lift, l.shadow_radius)
            })
            .collect()
    }

    /// How many light nodes its models have (the base's and the parts').
    pub fn lamp_count(&self) -> usize {
        self.lamps.len()
    }

    /// How much of the base model's surface faces a viewer in direction
    /// `towards` (from the model, in its space): its vertices' normals,
    /// summed as far as they point that way. A flat thing made to hang on
    /// a wall (a banner, wall weeds) faces one way only, and seen from
    /// behind shows nothing.
    pub fn facing(&self, towards: Vec3) -> f32 {
        let gm = &self.base.gpu;
        let mut sum = 0.0;
        for (i, node) in gm.model.nodes.iter().enumerate() {
            let mg_mdl::NodeKind::Mesh(mesh) = &node.kind else { continue };
            if !mesh.render {
                continue;
            }
            let at = gm.rest.get(i).copied().unwrap_or(Mat4::IDENTITY);
            for n in &mesh.normals {
                sum +=
                    at.transform_vector3(Vec3::from(*n)).normalize_or_zero().dot(towards).max(0.0);
            }
        }
        sum
    }

    /// How much of it a viewer in direction `towards` (from the model, in
    /// its space) sees at rest, square meters: the drawn triangles of its
    /// models (the base's and the parts') that face that way, each by its
    /// area as seen from there. Unlike [`Composed::facing`] it goes by
    /// area and takes every part: a sword's blade (a part of its own) has
    /// as many vertices along its edges as on its flats, and from the side
    /// of its flat shows many times what it shows edge on.
    pub fn seen_area(&self, towards: Vec3) -> f32 {
        let towards = towards.normalize_or_zero();
        let mut sum = 0.0;
        self.each_mesh_in(&self.stance(None, 0.0), &mut |mesh, places| {
            let corner = |i: u32| places.get(i as usize).copied();
            for [a, b, c] in mesh.triangles() {
                if let (Some(a), Some(b), Some(c)) = (corner(a), corner(b), corner(c)) {
                    sum += ((b - a).cross(c - a).dot(towards) * 0.5).max(0.0);
                }
            }
        });
        sum
    }

    /// Where the vertices of its drawn meshes (the base's and the parts')
    /// are as it stands in `stance`, a skin's where its bones put them:
    /// what a picture of it is framed on, as tightly as the picture sees
    /// it (a dragon is long and its box, corner to corner, much more).
    pub fn points_in(&self, stance: &Stance) -> Vec<Vec3> {
        let mut points = Vec::new();
        self.each_mesh_in(stance, &mut |_, places| points.extend_from_slice(places));
        points
    }

    /// Each drawn mesh of its models with its vertices where `stance`
    /// puts them, in the preview's space.
    fn each_mesh_in(&self, stance: &Stance, each: &mut dyn FnMut(&mg_mdl::Mesh, &[Vec3])) {
        for (gm, nodes, to) in self.models_in(stance) {
            for m in &gm.meshes {
                let Some(mesh) = gm.model.nodes.get(m.node).and_then(|n| n.mesh()) else {
                    continue;
                };
                let places: Vec<_> =
                    skinned_places(gm, m, nodes, to).map(Iterator::collect).unwrap_or_else(|| {
                        let at = to * nodes.get(m.node).copied().unwrap_or(Mat4::IDENTITY);
                        mesh.vertices.iter().map(|v| at.transform_point3(Vec3::from(*v))).collect()
                    });
                each(mesh, &places);
            }
        }
    }

    /// Bounds of everything in the rest pose (for framing a camera).
    pub fn bounds(&self) -> (Vec3, Vec3) {
        self.bounds_of(&self.stance(None, 0.0))
    }

    /// The box around the base model's meshes that are not drawn (`render
    /// 0`), at rest: what a model of nothing to see is still the size of.
    /// The game's invisible object is a box 0.6 m across and 0.18 m tall
    /// that is never drawn, which Aurora outlines where it is selected.
    /// `None` for a model with none.
    pub fn hidden_bounds(&self) -> Option<(Vec3, Vec3)> {
        let gm = &self.base.gpu;
        let mut bounds: Option<(Vec3, Vec3)> = None;
        for (i, node) in gm.model.nodes.iter().enumerate() {
            let mg_mdl::NodeKind::Mesh(mesh) = &node.kind else { continue };
            if mesh.render {
                continue;
            }
            let at = gm.rest.get(i).copied().unwrap_or(Mat4::IDENTITY);
            for v in &mesh.vertices {
                let v = at.transform_point3(Vec3::from(*v));
                let (min, max) = bounds.unwrap_or((v, v));
                bounds = Some((min.min(v), max.max(v)));
            }
        }
        bounds
    }

    /// [`Composed::bounds`] as it stands in `animation` at `t`: a creature
    /// whose skeleton plays another body's animations at a scale stands
    /// taller or shorter than at rest, and a picture framed by its rest
    /// cut its head off.
    pub fn bounds_in(&self, animation: Option<&str>, t: f32) -> (Vec3, Vec3) {
        self.bounds_of(&self.stance(animation, t))
    }

    /// How it stands in `animation` at `t` (`None`, or one it lacks: at
    /// rest): its models' nodes, as [`Composed::bounds_in`] boxes it and
    /// [`Composed::ray_hit_in`] meets it. Made once and kept, a click on
    /// it is tried against what the box is around.
    pub fn stance(&self, animation: Option<&str>, t: f32) -> Stance {
        self.stance_posed(&self.sample(animation, t))
    }

    /// How it stands in `pose` ([`Composed::sample`], [`Composed::blend`]):
    /// [`Composed::stance`] of an object drawn blended, boxed and picked as
    /// it is drawn.
    pub fn stance_posed(&self, pose: &Pose) -> Stance {
        let base = self.base_in(pose);
        // The parts: each as [`Composed::instances_posed`] draws it (those
        // that play it, wings, tails and robes, as they stand in it; the
        // others on the base's nodes).
        let parts = (self.parts.iter().enumerate())
            .map(|(i, p)| {
                let at = p.attach.and_then(|i| base.get(i).copied()).unwrap_or(Mat4::IDENTITY);
                let (hung, bones) = p.hung(at);
                let posed = self.part_in(i, p, pose, &base, bones).map(Arc::unwrap_or_clone);
                (posed, hung)
            })
            .collect();
        Stance { base: Arc::unwrap_or_clone(base), parts }
    }

    /// Its models with the nodes `stance` has: the base's, and each
    /// part's with where it hangs.
    fn models_in<'a: 's, 's>(
        &'a self,
        stance: &'s Stance,
    ) -> impl Iterator<Item = (&'a GpuModel, &'s [Mat4], Mat4)> + 's {
        let base = std::iter::once((&*self.base.gpu, stance.base.as_slice(), Mat4::IDENTITY));
        let parts =
            self.parts.iter().zip(&stance.parts).map(|(p, (posed, hung))| {
                (&*p.gpu, posed.as_deref().unwrap_or(&p.gpu.rest), *hung)
            });
        base.chain(parts)
    }

    /// How far along a ray (from `origin` along `dir`, in the preview's own
    /// space; in units of `dir`) it first meets one of the drawn
    /// triangles, at rest: what a click is on, where the box around the
    /// whole is much more than the model. `None` past it all (and for a
    /// preview with no mesh to meet, an emitter alone: see
    /// [`Composed::has_meshes`]).
    pub fn ray_hit(&self, origin: Vec3, dir: Vec3) -> Option<f32> {
        self.ray_hit_in(&self.stance(None, 0.0), origin, dir)
    }

    /// [`Composed::ray_hit`] with its nodes as `stance` has them
    /// ([`Composed::stance`]): a creature as it stands in its pause, where
    /// its box is.
    pub fn ray_hit_in(&self, stance: &Stance, origin: Vec3, dir: Vec3) -> Option<f32> {
        self.ray_hit_in_where(stance, origin, dir, |_| true)
    }

    /// As [`Self::ray_hit_in`], skipping crossings the view has cut away.
    /// `keep(t)` tests a distance in units of `dir`. Crossings can come in
    /// any order. Rejected faces never hide a farther face of this model.
    pub fn ray_hit_in_where(
        &self,
        stance: &Stance,
        origin: Vec3,
        dir: Vec3,
        keep: impl Fn(f32) -> bool,
    ) -> Option<f32> {
        let mut best = None;
        self.pick_meshes(stance, |mesh, _| best = mesh.nearer(origin, dir, best, &keep));
        best
    }

    /// Every place a ray (from `origin` along `dir`, in the preview's own
    /// space; in units of `dir`) crosses one of the drawn triangles, with
    /// its nodes as `stance` has them: how far along, and the triangle's
    /// unit normal there in the preview's space. [`Composed::ray_hit_in`]
    /// is the nearest of them. The normal is the triangle's own (its
    /// corners', not its vertices' smoothed ones, which lean at a box's
    /// edges), turned to the side its vertices' normals face; where they
    /// have none, the side its corners go anticlockwise round, as the
    /// game's models face (as `plc_chest1`'s lid does).
    pub fn ray_crossings_in(&self, stance: &Stance, origin: Vec3, dir: Vec3) -> Vec<(f32, Vec3)> {
        let mut out = Vec::new();
        let facing = |a: Vec3, b: Vec3, c: Vec3, along: Option<Vec3>| {
            let n = (b - a).cross(c - a);
            match along {
                Some(v) if v.dot(n) < 0.0 => -n,
                _ => n,
            }
        };
        self.ray_triangles(stance, origin, dir, |t, [a, b, c], tri, mesh, inverse| {
            let Some(inverse) = inverse else {
                // A skinned mesh, by its corners' order: its normals are
                // where it was bound.
                out.push((t, facing(a, b, c, None).normalize_or_zero()));
                return;
            };
            // (The vertices' normals of a triangle, summed: the side it
            // faces.)
            let n = |i: u32| mesh.normals.get(i as usize).copied().map(Vec3::from);
            let along = (|| Some(n(tri[0])? + n(tri[1])? + n(tri[2])?))();
            // (A normal out of the mesh's space: by the inverse's
            // transpose, which keeps it square to a scaled face.)
            let n = inverse.transpose().transform_vector3(facing(a, b, c, along));
            out.push((t, n.normalize_or_zero()));
        });
        out
    }

    /// Prepare one pose for several rays. The box and all the rays use
    /// the same skinned vertices. Rigid meshes keep their own vertices.
    /// Make a new pick when the pose changes.
    pub fn prepare_pick(&self, stance: &Stance) -> PreparedPick<'_> {
        let mut meshes = Vec::new();
        let mut bounds: Option<(Vec3, Vec3)> = None;
        self.pick_meshes(stance, |mesh, world| {
            let reached = match &mesh.space {
                PickSpace::Skin(points) => mg_render::box_of(points.iter().copied()),
                PickSpace::Rigid { min, max, .. } => mg_render::box_of(
                    mg_render::box_corners(*min, *max).map(|p| world.transform_point3(p)),
                ),
            };
            if let Some((a, b)) = reached {
                let (low, high) = bounds.unwrap_or((a, b));
                bounds = Some((low.min(a), high.max(b)));
            }
            meshes.push(mesh);
        });
        PreparedPick { meshes, bounds: bounds.unwrap_or_else(|| self.bounds_of(stance)) }
    }

    // For one ray, release each skin as soon as it has been visited.
    fn ray_triangles(
        &self,
        stance: &Stance,
        origin: Vec3,
        dir: Vec3,
        mut crossed: impl FnMut(f32, [Vec3; 3], [u32; 3], &mg_mdl::Mesh, Option<Mat4>),
    ) {
        self.pick_meshes(stance, |mesh, _| mesh.visit(origin, dir, &mut crossed));
    }

    fn pick_meshes<'a>(&'a self, stance: &Stance, mut each: impl FnMut(PickMesh<'a>, Mat4)) {
        for (gm, nodes, to) in self.models_in(stance) {
            for m in &gm.meshes {
                let Some(mesh) = gm.model.nodes.get(m.node).and_then(|n| n.mesh()) else {
                    continue;
                };
                if let Some(places) = skinned_places(gm, m, nodes, to) {
                    each(
                        PickMesh { mesh, space: PickSpace::Skin(places.collect()) },
                        Mat4::IDENTITY,
                    );
                } else {
                    let world = to * nodes.get(m.node).copied().unwrap_or(Mat4::IDENTITY);
                    let space =
                        PickSpace::Rigid { min: m.min, max: m.max, inverse: world.inverse() };
                    each(PickMesh { mesh, space }, world);
                }
            }
        }
    }

    /// Whether it draws any mesh (not an emitter or a light alone).
    pub fn has_meshes(&self) -> bool {
        self.models().any(|m| !m.meshes.is_empty())
    }

    /// The box around it with its nodes as `stance` has them (model
    /// space).
    pub fn bounds_of(&self, stance: &Stance) -> (Vec3, Vec3) {
        let reached = self.reached_of(stance);
        mg_render::box_of(reached).unwrap_or((Vec3::splat(-1.0), Vec3::splat(1.0)))
    }

    /// The points it reaches in `animation` at `t` (model space): each
    /// mesh's box's corners where its node puts it (a skinned mesh's
    /// vertices where its bones put them), or with no mesh its emitters'
    /// boxes' corners. Tighter than [`Composed::bounds_in`]'s one box: a
    /// view fits what it shows by them (the model viewer's Frame).
    pub fn reached_in(&self, animation: Option<&str>, t: f32) -> Vec<Vec3> {
        self.reached_of(&self.stance(animation, t)).collect()
    }

    fn reached_of<'a>(&'a self, stance: &'a Stance) -> impl Iterator<Item = Vec3> + 'a {
        // Stream skinned vertices straight into the bounding box. Only
        // picks and triangle areas need to index them more than once.
        let mut reached = self
            .models_in(stance)
            .flat_map(|(gm, nodes, to)| {
                gm.meshes.iter().flat_map(move |m| {
                    let skin = skinned_places(gm, m, nodes, to);
                    let corners = skin.is_none().then(|| {
                        let at = to * nodes.get(m.node).copied().unwrap_or(Mat4::IDENTITY);
                        mg_render::box_corners(m.min, m.max).map(|p| at.transform_point3(p))
                    });
                    skin.into_iter().flatten().chain(corners.into_iter().flatten())
                })
            })
            .peekable();
        // (No mesh to draw, as a fog of particles alone: the box its
        // emitters' particles fill.)
        let mut particles = Vec::new();
        if reached.peek().is_none() {
            for (gm, nodes, to) in self.models_in(stance) {
                for (i, n) in gm.model.nodes.iter().enumerate() {
                    if !matches!(n.kind, mg_mdl::NodeKind::Emitter(_)) {
                        continue;
                    }
                    let node = to * nodes.get(i).copied().unwrap_or(Mat4::IDENTITY);
                    let (low, high) = emitter_box(n);
                    particles.extend(
                        mg_render::box_corners(low, high).map(|p| node.transform_point3(p)),
                    );
                }
            }
        }
        reached.chain(particles)
    }
}

/// The box an emitter's particles fill, in its node's space: its area
/// (`xsize` by `ysize`, centimeters), as far along its Z as they fly
/// in their life (`velocity` times `lifeexp`, at most 20 m), widened by
/// half their largest size.
fn emitter_box(n: &mg_mdl::Node) -> (Vec3, Vec3) {
    let p = |name: &str| n.value(name).and_then(|v| v.first().copied()).unwrap_or(0.0);
    let (x, y) = (p("xsize").abs() / 200.0, p("ysize").abs() / 200.0);
    let reach = (p("velocity") * p("lifeexp")).clamp(-20.0, 20.0);
    let size = p("sizestart").abs().max(p("sizeend").abs()).min(20.0) / 2.0;
    let low = Vec3::new(-x, -y, reach.min(0.0)) - Vec3::splat(size);
    let high = Vec3::new(x, y, reach.max(0.0)) + Vec3::splat(size);
    (low, high)
}

/// How a preview stands: its models' nodes in an animation at a time, or
/// at rest ([`Composed::stance`]).
#[derive(Debug, Clone, Default)]
pub struct Stance {
    /// The base model's nodes.
    base: Vec<Mat4>,
    /// Each part's nodes (`None`: at rest), and where it hangs.
    parts: Vec<(Option<Vec<Mat4>>, Mat4)>,
}

/// The drawn triangles in one pose, for repeated picks in the model's space.
/// See [`Composed::prepare_pick`].
#[derive(Debug)]
pub struct PreparedPick<'a> {
    meshes: Vec<PickMesh<'a>>,
    bounds: (Vec3, Vec3),
}

impl PreparedPick<'_> {
    /// The same box as [`Composed::bounds_of`].
    pub fn bounds(&self) -> (Vec3, Vec3) {
        self.bounds
    }

    /// Nearest hit in units of `dir`, as for [`Composed::ray_hit_in`].
    pub fn ray_hit(&self, origin: Vec3, dir: Vec3) -> Option<f32> {
        self.ray_hit_where(origin, dir, |_| true)
    }

    /// Nearest retained hit as in [`Composed::ray_hit_in_where`].
    pub fn ray_hit_where(
        &self,
        origin: Vec3,
        dir: Vec3,
        keep: impl Fn(f32) -> bool,
    ) -> Option<f32> {
        ray_box(origin, dir, self.bounds.0, self.bounds.1)?;
        self.meshes.iter().fold(None, |best, mesh| mesh.nearer(origin, dir, best, &keep))
    }
}

#[derive(Debug)]
struct PickMesh<'a> {
    mesh: &'a mg_mdl::Mesh,
    space: PickSpace,
}

#[derive(Debug)]
enum PickSpace {
    Skin(Vec<Vec3>),
    Rigid { min: Vec3, max: Vec3, inverse: Mat4 },
}

impl PickMesh<'_> {
    fn nearer(
        &self,
        origin: Vec3,
        dir: Vec3,
        mut best: Option<f32>,
        keep: &impl Fn(f32) -> bool,
    ) -> Option<f32> {
        self.visit(origin, dir, |t, _, _, _, _| {
            if best.is_none_or(|b| t < b) && keep(t) {
                best = Some(t);
            }
        });
        best
    }

    fn visit(
        &self,
        origin: Vec3,
        dir: Vec3,
        mut crossed: impl FnMut(f32, [Vec3; 3], [u32; 3], &mg_mdl::Mesh, Option<Mat4>),
    ) {
        // Skin corners are in model space. For a rigid mesh, transform
        // the ray instead. The affine map preserves its parameter.
        let (o, d, inverse) = match &self.space {
            PickSpace::Skin(_) => (origin, dir, None),
            PickSpace::Rigid { min, max, inverse } => {
                let (o, d) = (inverse.transform_point3(origin), inverse.transform_vector3(dir));
                if ray_box(o, d, *min, *max).is_none() {
                    return;
                }
                (o, d, Some(*inverse))
            }
        };
        let corner = |i: u32| match &self.space {
            PickSpace::Skin(points) => points.get(i as usize).copied(),
            PickSpace::Rigid { .. } => self.mesh.vertices.get(i as usize).copied().map(Vec3::from),
        };
        for tri @ [a, b, c] in self.mesh.triangles() {
            if let (Some(a), Some(b), Some(c)) = (corner(a), corner(b), corner(c))
                && let Some(t) = ray_triangle(o, d, a, b, c)
            {
                crossed(t, [a, b, c], tri, self.mesh, inverse);
            }
        }
    }
}

/// A drawn mesh's skin, if it is skinned: its bones, and each vertex's
/// weights and place in the skin node's space.
type Skinned<'a> = (&'a mg_render::model::GpuSkin, &'a [[(u16, f32); 4]], &'a [[f32; 3]]);

fn skinned<'a>(gm: &'a GpuModel, m: &'a mg_render::model::GpuMesh) -> Option<Skinned<'a>> {
    let skin = m.skin.as_ref()?;
    let mesh = gm.model.nodes.get(m.node)?.mesh()?;
    match &mesh.extra {
        mg_mdl::MeshExtra::Skin(s) if s.weights.len() == mesh.vertices.len() => {
            Some((skin, &s.weights, &mesh.vertices))
        }
        _ => None,
    }
}

/// Where a skinned mesh's bones put each of its vertices, as the renderer
/// draws them (`nodes`: its model's pose; `to`: from the model's space);
/// `None` for a mesh that is not skinned.
fn skinned_places<'a>(
    gm: &'a GpuModel,
    m: &'a mg_render::model::GpuMesh,
    nodes: &[Mat4],
    to: Mat4,
) -> Option<impl Iterator<Item = Vec3> + 'a> {
    let (skin, weights, vertices) = skinned(gm, m)?;
    let node = nodes.get(m.node).copied().unwrap_or(Mat4::IDENTITY);
    let bones: Vec<Mat4> = skin
        .bones
        .iter()
        .zip(&skin.inverse_bind)
        // (A bone that is no node of the model holds the mesh where it
        // is, as the renderer has it.)
        .map(|(&b, bind)| to * nodes.get(b).copied().unwrap_or(Mat4::IDENTITY) * *bind)
        .collect();
    let place = move |(v, weights): (&[f32; 3], &[(u16, f32); 4])| {
        let v = Vec3::from(*v);
        let (mut at, mut total) = (Vec3::ZERO, 0.0);
        for &(bone, weight) in weights {
            if let Some(m) = bones.get(usize::from(bone)).filter(|_| weight > 0.0) {
                at += m.transform_point3(v) * weight;
                total += weight;
            }
        }
        // (A vertex no bone holds stays with the mesh's node.)
        if total > 0.0 { at / total } else { (to * node).transform_point3(v) }
    };
    Some(vertices.iter().zip(weights).map(place))
}

/// A camera looking at `points` from `yaw` and `pitch` (radians, as
/// [`mg_render::Camera::orbit`] takes them), framed tightly on them: what
/// it looks at, and how far from it, so that every point is within a view
/// `fov_y` tall (radians) and `aspect` times as wide, as the view sees
/// them (a long thing seen from its side fills its picture, where a ball
/// around its box left most of the picture empty). `None` for no points.
pub fn framed_on(
    points: &[Vec3],
    (yaw, pitch): (f32, f32),
    fov_y: f32,
    aspect: f32,
) -> Option<(Vec3, f32)> {
    let dir = Vec3::new(pitch.cos() * yaw.cos(), pitch.cos() * yaw.sin(), pitch.sin());
    let right = Vec3::Z.cross(dir).normalize_or_zero();
    let up = dir.cross(right);
    // In the view's axes: across, up, and towards the eye.
    let seen = |p: &Vec3| Vec3::new(p.dot(right), p.dot(up), p.dot(dir));
    let first = seen(points.first()?);
    let (min, max) = points.iter().map(seen).fold((first, first), |(a, b), p| (a.min(p), b.max(p)));
    let mid = (min + max) * 0.5;
    let target = right * mid.x + up * mid.y + dir * mid.z;
    let ty = (fov_y * 0.5).tan();
    let tx = ty * aspect.max(0.01);
    // (Each point within the view's edges, from where the eye is.)
    let distance = points.iter().fold(0.05f32, |d, p| {
        let v = seen(p) - mid;
        d.max(v.z + (v.x.abs() / tx).max(v.y.abs() / ty))
    });
    Some((target, distance))
}

/// How far along a ray (from `origin` along `dir`) it meets the box
/// `min`..`max`, if it does: 0 from inside it (the slab test; the area
/// view's picking takes it too).
pub fn ray_box(origin: Vec3, dir: Vec3, min: Vec3, max: Vec3) -> Option<f32> {
    ray_box_range(origin, dir, min, max).map(|(near, _)| near)
}

/// The part of the ray inside the box, from entry to exit. The area's
/// walkmesh traversal needs both ends of the same interval as [`ray_box`].
pub fn ray_box_range(origin: Vec3, dir: Vec3, min: Vec3, max: Vec3) -> Option<(f32, f32)> {
    let (mut near, mut far) = (f32::MIN, f32::MAX);
    for axis in 0..3 {
        if dir[axis].abs() < 1e-9 {
            if origin[axis] < min[axis] || origin[axis] > max[axis] {
                return None;
            }
            continue;
        }
        let a = (min[axis] - origin[axis]) / dir[axis];
        let b = (max[axis] - origin[axis]) / dir[axis];
        near = near.max(a.min(b));
        far = far.min(a.max(b));
    }
    (near <= far && far >= 0.0).then_some((near.max(0.0), far))
}

/// How far along a ray it meets a triangle (either face), ahead of its
/// origin (Möller–Trumbore).
pub fn ray_triangle(origin: Vec3, dir: Vec3, a: Vec3, b: Vec3, c: Vec3) -> Option<f32> {
    let (ab, ac) = (b - a, c - a);
    let p = dir.cross(ac);
    let det = ab.dot(p);
    if det.abs() < 1e-12 {
        return None;
    }
    let inv = 1.0 / det;
    let s = origin - a;
    let u = s.dot(p) * inv;
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let q = s.cross(ab);
    let v = dir.dot(q) * inv;
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    let t = ac.dot(q) * inv;
    (t >= 0.0).then_some(t)
}

#[cfg(test)]
mod ray_tests {
    use super::*;

    #[test]
    fn a_rigid_part_s_skin_meshes_are_not_drawn() {
        use mg_mdl::{Mesh, MeshExtra, Node, NodeKind};
        let mesh =
            |extra| NodeKind::Mesh(Box::new(Mesh { render: true, extra, ..Default::default() }));
        let mut model = Model::default();
        model.nodes.push(Node::new("plain", mesh(MeshExtra::None)));
        model.nodes.push(Node::new("skin", mesh(MeshExtra::Skin(Default::default()))));
        let rigid = without_skins(Arc::new(model), None);
        let drawn: Vec<bool> = rigid.nodes.iter().map(|n| n.mesh().unwrap().render).collect();
        assert_eq!(drawn, [true, false]);
        // One without skins is the same model, not a copy.
        let mut plain = Model::default();
        plain.nodes.push(Node::new("plain", mesh(MeshExtra::None)));
        let plain = Arc::new(plain);
        assert!(Arc::ptr_eq(&without_skins(plain.clone(), None), &plain));
    }

    /// A body part whose mesh is a skin weighted to a bone of the
    /// skeleton, which is no node of the part.
    const SKINNED_PART: &str = "newmodel part\nsetsupermodel part NULL\n\
        classification character\nbeginmodelgeom part\nnode dummy part\n  parent NULL\n\
        endnode\nnode skin part_g\n  parent part\n  bitmap part\n\
        verts 3\n    0 0 0\n    1 0 0\n    0 1 0\n\
        tverts 3\n    0 0 0\n    1 0 0\n    0 1 0\n\
        faces 1\n    0 1 2 1 0 1 2 0\n\
        weights 3\n    torso_g 1.0\n    torso_g 1.0\n    torso_g 1.0\n\
        endnode\nendmodelgeom part\ndonemodel part\n";

    /// A skeleton for it: the part hangs from `pelvis_g`, half a meter
    /// below `torso_g`.
    fn skeleton() -> Model {
        Model::read(SKELETON.as_bytes()).unwrap()
    }

    const SKELETON: &str = "newmodel base\nsetsupermodel base NULL\nclassification character\n\
        beginmodelgeom base\nnode dummy base\n  parent NULL\nendnode\n\
        node dummy pelvis_g\n  parent base\n  position 0 0 0.5\nendnode\n\
        node dummy torso_g\n  parent base\n  position 0 0 1\nendnode\n\
        endmodelgeom base\ndonemodel base\n";

    /// The part as compiled against the skeleton (as Beamdog's HD bodies
    /// are): its bone is the skeleton's `torso_g` (node 2), and its bind
    /// pose has one entry per node of the skeleton.
    fn bound_part() -> Model {
        let mut part = Model::read(SKINNED_PART.as_bytes()).unwrap();
        let mg_mdl::NodeKind::Mesh(m) = &mut part.nodes[1].kind else { panic!("a mesh") };
        let count = m.vertices.len();
        let mg_mdl::MeshExtra::Skin(s) = &mut m.extra else { panic!("a skin") };
        s.bones = vec![2];
        s.weights = vec![[(0, 1.0), (0, 0.0), (0, 0.0), (0, 0.0)]; count];
        s.inverse_bind = vec![([0.0, 0.0, 0.0, 1.0], [0.0; 3]); 3];
        part
    }

    /// A held item's skin weighted to a node of its own (a bow's string
    /// to its dummies) is drawn, text and compiled, as the client draws
    /// one (`batch10_held_skin`); one weighted to the skeleton's is not.
    #[test]
    fn a_held_item_s_skin_of_its_own_nodes_is_drawn() {
        let own = SKINNED_PART
            .replace(
                "node skin part_g",
                "node dummy tip\n  parent part\n  position 0 0 1\nendnode\nnode skin part_g",
            )
            .replace("torso_g 1.0", "tip 1.0");
        let drawn = |model: Model| {
            let rigid = without_skins(Arc::new(model), None);
            rigid.nodes.iter().find_map(|n| n.mesh()).expect("a mesh").render
        };
        let as_text = Model::read(own.as_bytes()).unwrap();
        let compiled = mg_mdl::compile::compile(own.as_bytes(), &Default::default()).unwrap();
        let as_binary = Model::read(&compiled.binary).unwrap();
        assert!(drawn(as_text), "text, weighted to its own dummy: drawn");
        assert!(drawn(as_binary), "compiled, weighted to its own dummy: drawn");
        assert!(!drawn(Model::read(SKINNED_PART.as_bytes()).unwrap()), "to the skeleton's: not");
    }

    #[test]
    fn a_body_part_s_skin_is_drawn_as_the_game_draws_it() {
        // As text, and compiled (on its own, not against the skeleton).
        let skeleton = skeleton();
        let drawn = |model: Model, body_part: bool| {
            let rigid = without_skins(Arc::new(model), body_part.then_some(&skeleton));
            rigid.nodes.iter().find_map(|n| n.mesh()).expect("a mesh").render
        };
        let text = SKINNED_PART;
        let as_text = Model::read(text.as_bytes()).unwrap();
        let compiled = mg_mdl::compile::compile(text.as_bytes(), &Default::default()).unwrap();
        let as_binary = Model::read(&compiled.binary).unwrap();
        assert!(matches!(as_binary.nodes[1].mesh().unwrap().extra, mg_mdl::MeshExtra::Skin(_)));
        assert!(drawn(as_text.clone(), true), "text, a body part: a plain mesh");
        assert!(!drawn(as_binary.clone(), true), "compiled, a body part: not drawn");
        assert!(!drawn(as_text, false), "text, a held item: not drawn");
        assert!(!drawn(as_binary, false), "compiled, a held item: not drawn");
        // Compiled against the skeleton: drawn as a body part, its bone
        // moved onto a stand-in for the skeleton's node.
        assert!(drawn(bound_part(), true), "bound to the skeleton, a body part: drawn");
        assert!(!drawn(bound_part(), false), "bound to the skeleton, a held item: not drawn");
        let (on, at) = on_skeleton(&bound_part(), &skeleton).expect("bound to the skeleton");
        assert_eq!((at.from, at.nodes.as_slice()), (2, [0, 1, 2].as_slice()));
        assert_eq!(on.nodes.len(), 5);
        assert_eq!(on.nodes[4].name, "torso_g");
        let mg_mdl::MeshExtra::Skin(s) = &on.nodes[1].mesh().unwrap().extra else { panic!() };
        assert_eq!((s.bones.as_slice(), s.inverse_bind.len()), ([4].as_slice(), 5));
        assert!(on_skeleton(&Model::read(text.as_bytes()).unwrap(), &skeleton).is_none());
    }

    /// A skin's bones are found by a depth-first walk of the skeleton's
    /// tree, whatever order its nodes are listed in.
    #[test]
    fn a_skeleton_s_tree_is_walked_depth_first() {
        // (Declared s, arm, head, hand under arm: file order is not the
        // tree's.)
        let text = "newmodel s\nsetsupermodel s NULL\nbeginmodelgeom s\n\
            node dummy s\n  parent NULL\nendnode\n\
            node dummy arm\n  parent s\nendnode\n\
            node dummy head\n  parent s\nendnode\n\
            node dummy hand\n  parent arm\nendnode\n\
            endmodelgeom s\ndonemodel s\n";
        let m = Model::read(text.as_bytes()).unwrap();
        let names: Vec<&str> = m.tree_order().iter().map(|&i| m.nodes[i].name.as_str()).collect();
        assert_eq!(names, ["s", "arm", "hand", "head"]);
    }

    /// Beamdog's HD bodies showed only their head and pelvis (a builder's
    /// report): their other parts are skins compiled against the skeleton,
    /// which follow its bones, not the node they hang from.
    #[test]
    fn a_body_part_bound_to_the_skeleton_follows_its_bones() {
        let Some(gpu) = crate::test_gpu() else { return };
        let (base, part) = (Arc::new(skeleton()), Arc::new(bound_part()));
        let load = |name: &str| match name {
            "base" => Some(base.clone()),
            "part" => Some(part.clone()),
            _ => None,
        };
        let part = crate::Part { attach: Some("pelvis_g".into()), ..crate::Part::new("part") };
        let preview = Preview { parts: vec![part], ..Preview::model("base") };
        let c = Composed::new(&gpu, &preview, &load).unwrap();
        // At `torso_g`, a meter up, not at `pelvis_g` where it hangs.
        let (min, max) = c.bounds();
        assert!((min.z - 1.0).abs() < 1e-4 && (max.z - 1.0).abs() < 1e-4, "{min} {max}");
        assert!((max.x - 1.0).abs() < 1e-4 && (max.y - 1.0).abs() < 1e-4, "{min} {max}");
        let instances = c.instances(None, 0.0, Mat4::IDENTITY);
        let pose = instances[1].pose.as_ref().expect("posed by the skeleton");
        let torso = instances[1].transform * pose[4];
        assert!(torso.w_axis.truncate().abs_diff_eq(Vec3::Z, 1e-5), "{torso}");
        // Clicked where it is drawn.
        assert!(
            c.ray_hit(Vec3::new(0.2, 0.2, 5.0), Vec3::NEG_Z)
                .is_some_and(|t| (t - 4.0).abs() < 1e-4)
        );
    }

    /// A body part's skin weighted to nodes of its own part and compiled
    /// against it (its bind pose the part's) is drawn where the client
    /// draws it (`batch10_own_part_skin`): each bone's number taken for the
    /// skeleton's node of that number, posed by it through the part's bind
    /// pose. Weighted to the part's bone (node 1, half a meter over the
    /// part's root and turned), the triangle stands at the skeleton's node 1
    /// (`pelvis_g`, half a meter up) as it stands at the bone, the bone's
    /// place and turn undone; weighted to the part's root (node 0), at the
    /// skeleton's root, as the part has it. Not drawn as text. (The part
    /// has more nodes than the skeleton: its bind pose is the part's.)
    #[test]
    fn a_body_part_s_skin_of_its_own_nodes_is_posed_by_the_skeleton_s_nodes_of_their_numbers() {
        let Some(gpu) = crate::test_gpu() else { return };
        // (The bone turned 90 degrees about z: x to y, y to -x.)
        let part_text = |bone: &str| {
            format!(
                "newmodel part\nsetsupermodel part NULL\nclassification character\n\
                 beginmodelgeom part\nnode dummy part\n  parent NULL\nendnode\n\
                 node dummy part_b\n  parent part\n  position 0.25 0 0.3\n  \
                 orientation 0 0 1 1.5707964\nendnode\n\
                 node skin part_s\n  parent part\n  bitmap part\n\
                 verts 3\n    0.25 0 0.3\n    0.25 1 0.3\n    -0.75 0 0.3\n\
                 tverts 3\n    0 0 0\n    1 0 0\n    0 1 0\n\
                 faces 1\n    0 1 2 1 0 1 2 0\n\
                 weights 3\n    {bone} 1.0\n    {bone} 1.0\n    {bone} 1.0\n\
                 endnode\nnode dummy part_c\n  parent part\nendnode\n\
                 endmodelgeom part\ndonemodel part\n"
            )
        };
        let base = Arc::new(skeleton());
        let bounds = |text: String, compiled: bool| {
            let part = Arc::new(if compiled {
                let binary =
                    mg_mdl::compile::compile(text.as_bytes(), &Default::default()).unwrap().binary;
                Model::read(&binary).unwrap()
            } else {
                Model::read(text.as_bytes()).unwrap()
            });
            let load = |name: &str| match name {
                "base" => Some(base.clone()),
                "part" => Some(part.clone()),
                _ => None,
            };
            let part = crate::Part { attach: Some("torso_g".into()), ..crate::Part::new("part") };
            let preview = Preview { parts: vec![part], ..Preview::model("base") };
            let c = Composed::new(&gpu, &preview, &load).unwrap();
            let drawn =
                c.parts[0].gpu.model.nodes.iter().any(|n| n.mesh().is_some_and(|m| m.render));
            drawn.then(|| c.bounds())
        };
        let near = |a: Vec3, b: Vec3| a.abs_diff_eq(b, 1e-4);
        let (min, max) = bounds(part_text("part_b"), true).expect("drawn");
        assert!(
            near(min, Vec3::new(0.0, 0.0, 0.5)) && near(max, Vec3::new(1.0, 1.0, 0.5)),
            "{min} {max}"
        );
        let (min, max) = bounds(part_text("part"), true).expect("drawn");
        assert!(
            near(min, Vec3::new(-0.75, 0.0, 0.3)) && near(max, Vec3::new(0.25, 1.0, 0.3)),
            "{min} {max}"
        );
        assert!(bounds(part_text("part_b"), false).is_none(), "text: not drawn");
        assert!(bounds(part_text("part"), false).is_none(), "text: not drawn");
    }

    /// A builder's FFXIV-style body (a builder's report, 2026-11-04) drew
    /// nothing: capart.2da hangs its parts from the skeleton's own bones
    /// (`j_kosi`, `j_sebo_a`), not `*_g` nodes, and its parts' skins,
    /// compiled against the skeleton, were taken for a held item's and
    /// hidden; the client draws them (`reading_custom_skeleton_body`).
    /// And the skeleton has no animations of its own: its idle is its
    /// supermodel's supermodel's, which poses the skin's bone.
    #[test]
    fn a_body_part_bound_to_a_skeleton_of_its_own_names_follows_its_idle() {
        let Some(gpu) = crate::test_gpu() else { return };
        let rename = |text: &str| text.replace("pelvis_g", "j_kosi").replace("torso_g", "j_sebo_a");
        let mut base = Model::read(rename(SKELETON).as_bytes()).unwrap();
        base.supermodel = Some("chain1".into());
        // (The chain: base → chain1, with nothing, → chain2, with `pause1`,
        // which raises `j_sebo_a` to 2 m.)
        let link = |name: &str, supermodel: &str, anims: &str| {
            let text = format!(
                "newmodel {name}\nsetsupermodel {name} {supermodel}\nclassification character\n\
                 beginmodelgeom {name}\nnode dummy {name}\n  parent NULL\nendnode\n\
                 node dummy j_kosi\n  parent {name}\n  position 0 0 0.5\nendnode\n\
                 node dummy j_sebo_a\n  parent {name}\n  position 0 0 1\nendnode\n\
                 endmodelgeom {name}\n{anims}donemodel {name}\n"
            );
            Arc::new(Model::read(text.as_bytes()).unwrap())
        };
        let pause = "newanim pause1 chain2\n  length 1\n  transtime 0\n  animroot chain2\n\
            node dummy chain2\n  parent NULL\nendnode\n\
            node dummy j_sebo_a\n  parent chain2\n  positionkey 2\n    0 0 0 2\n    1 0 0 2\n\
            endnode\ndoneanim pause1 chain2\n";
        let (chain1, chain2) = (link("chain1", "chain2", ""), link("chain2", "NULL", pause));
        let mut part = bound_part();
        part.nodes[1].name = "j_sebo_a_skin".into();
        let (base, part) = (Arc::new(base), Arc::new(part));
        let load = |name: &str| match name {
            "base" => Some(base.clone()),
            "part" => Some(part.clone()),
            "chain1" => Some(chain1.clone()),
            "chain2" => Some(chain2.clone()),
            _ => None,
        };
        let part = crate::Part { attach: Some("j_kosi".into()), ..crate::Part::new("part") };
        let preview =
            Preview { parts: vec![part], idle: Some("pause1".into()), ..Preview::model("base") };
        let c = Composed::new(&gpu, &preview, &load).unwrap();
        // Drawn, at `j_sebo_a`, a meter up at rest.
        let (min, max) = c.bounds();
        assert!((min.z - 1.0).abs() < 1e-4 && (max.z - 1.0).abs() < 1e-4, "{min} {max}");
        assert_eq!(c.animations(), ["pause1"]);
        // Standing in its idle: the bone two meters up, and the skin with it.
        let instances = c.instances(c.idle.as_deref(), 0.5, Mat4::IDENTITY);
        let pose = instances[1].pose.as_ref().expect("posed by the skeleton");
        let bone = instances[1].transform * pose[4];
        assert!(bone.w_axis.truncate().abs_diff_eq(Vec3::Z * 2.0, 1e-5), "{bone}");
        // A held item's skin, hung there, is not drawn.
        let held = crate::Part { item: true, ..preview.parts[0].clone() };
        let preview = Preview { parts: vec![held], ..preview };
        let c = Composed::new(&gpu, &preview, &load).unwrap();
        assert_eq!(
            c.bounds(),
            Composed::new(&gpu, &Preview::model("base"), &load).unwrap().bounds()
        );
    }

    /// A part's own visual transform (a placed creature's head scaled,
    /// `Part::local`) places it within the node it hangs from: the part
    /// bound to the skeleton, twice the size about `pelvis_g` (half a meter
    /// up), has its torso at 1.5 m and is twice as wide, drawn and boxed
    /// alike.
    #[test]
    fn a_part_s_own_visual_transform_places_it_about_its_node() {
        let Some(gpu) = crate::test_gpu() else { return };
        let (base, part) = (Arc::new(skeleton()), Arc::new(bound_part()));
        let load = |name: &str| match name {
            "base" => Some(base.clone()),
            "part" => Some(part.clone()),
            _ => None,
        };
        let twice = crate::visual_matrix(2.0, [0.0; 3], [0.0; 3]);
        let part = crate::Part {
            attach: Some("pelvis_g".into()),
            local: Some(twice),
            ..crate::Part::new("part")
        };
        let preview = Preview { parts: vec![part], ..Preview::model("base") };
        let c = Composed::new(&gpu, &preview, &load).unwrap();
        let (min, max) = c.bounds();
        assert!((min.z - 1.5).abs() < 1e-4 && (max.z - 1.5).abs() < 1e-4, "{min} {max}");
        assert!((max.x - 2.0).abs() < 1e-4 && (max.y - 2.0).abs() < 1e-4, "{min} {max}");
        let instances = c.instances(None, 0.0, Mat4::IDENTITY);
        let pose = instances[1].pose.as_ref().expect("posed by the skeleton");
        let torso = instances[1].transform * pose[4];
        assert!(torso.w_axis.truncate().abs_diff_eq(Vec3::Z * 1.5, 1e-5), "{torso}");
    }

    /// An animated part (wings, a tail) without the animation asked plays
    /// none of its own: the game's `c_wings2`, whose animations are all a
    /// creature's, stands spread on a human playing `pause1` in the
    /// client, as at rest (`reading_wings_without_bones`, 2026-11-01),
    /// where its `creadyl` hung it edge on.
    #[test]
    fn an_animated_part_without_the_animation_plays_none_of_its_own() {
        let Some(gpu) = crate::test_gpu() else { return };
        let base = "newmodel base\nsetsupermodel base NULL\nclassification character\n\
            beginmodelgeom base\nnode dummy base\n  parent NULL\nendnode\n\
            endmodelgeom base\n\
            newanim pause1 base\n  length 1\n  transtime 0\n  animroot base\n\
            node dummy base\n  parent NULL\nendnode\ndoneanim pause1 base\n\
            donemodel base\n";
        let wing = "newmodel wing\nsetsupermodel wing NULL\nclassification character\n\
            beginmodelgeom wing\nnode dummy wing\n  parent NULL\nendnode\n\
            node dummy bone\n  parent wing\n  position 0 0 0\nendnode\n\
            endmodelgeom wing\n\
            newanim creadyl wing\n  length 1\n  transtime 0\n  animroot wing\n\
            node dummy wing\n  parent NULL\nendnode\n\
            node dummy bone\n  parent wing\n  positionkey 2\n    0 1 0 0\n    1 1 0 0\nendnode\n\
            doneanim creadyl wing\ndonemodel wing\n";
        let (base, wing) = (
            Arc::new(Model::read(base.as_bytes()).unwrap()),
            Arc::new(Model::read(wing.as_bytes()).unwrap()),
        );
        let load = |name: &str| match name {
            "base" => Some(base.clone()),
            "wing" => Some(wing.clone()),
            _ => None,
        };
        let part = crate::Part { animated: true, ..crate::Part::new("wing") };
        let preview = Preview { parts: vec![part], ..Preview::model("base") };
        let c = Composed::new(&gpu, &preview, &load).unwrap();
        let bone_x = |animation: &str| {
            let instances = c.instances(Some(animation), 0.5, Mat4::IDENTITY);
            instances[1].pose.as_ref().map_or(0.0, |pose| pose[1].w_axis.x)
        };
        assert!(bone_x("pause1").abs() < 1e-5, "standing: the wing at rest");
        assert!((bone_x("creadyl") - 1.0).abs() < 1e-5, "its own, asked: played");
        let stance = c.stance(Some("pause1"), 0.5);
        let at_rest = stance.parts[0].0.as_ref().is_none_or(|p| p[1].w_axis.x.abs() < 1e-5);
        assert!(at_rest, "its stance as it is drawn");
        // And where the base has none of the name and the part has: it is
        // drawn playing its own, and boxed and picked as it is drawn (its
        // stance had it at rest: the review's M15). Whatever is asked, a
        // part's stance is its instance's pose.
        for asked in [Some("creadyl"), Some("pause1"), Some("nothing"), None] {
            let drawn = c.instances(asked, 0.5, Mat4::IDENTITY)[1].pose.clone();
            let stance = c.stance(asked, 0.5);
            assert_eq!(stance.parts[0].0.as_ref(), drawn.as_deref(), "{asked:?}");
        }
        let stance = c.stance(Some("creadyl"), 0.5);
        assert!((stance.parts[0].0.as_ref().unwrap()[1].w_axis.x - 1.0).abs() < 1e-5);
    }

    /// A model of scale 2 on one of 3 plays the owner's animation at 6, as
    /// the client does (`batch6_supermodel_chain`: the owner's own scale,
    /// here 0.5, not counted), and a part worn on it (a cloak's bone)
    /// moves at the same scale; the middle model's animation at 2.
    #[test]
    fn a_chain_of_scaled_supermodels_plays_at_each_link_s_scale() {
        let Some(gpu) = crate::test_gpu() else { return };
        let model = |name: &str, sup: &str, scale: f32, anim: &str| {
            let anim = if anim.is_empty() {
                String::new()
            } else {
                format!(
                    "newanim {anim} {name}\n  length 1\n  transtime 0\n  animroot {name}\n\
                     node dummy {name}\n  parent NULL\nendnode\n\
                     node dummy bone\n  parent {name}\n  positionkey 1\n    0 1 0 0\nendnode\n\
                     doneanim {anim} {name}\n"
                )
            };
            let text = format!(
                "newmodel {name}\nsetsupermodel {name} {sup}\nclassification character\n\
                 setanimationscale {scale}\nbeginmodelgeom {name}\nnode dummy {name}\n  parent NULL\n\
                 endnode\nnode dummy bone\n  parent {name}\n  position 0 0 0\nendnode\n\
                 endmodelgeom {name}\n{anim}donemodel {name}\n"
            );
            Arc::new(Model::read(text.as_bytes()).unwrap())
        };
        let owner = model("owner", "NULL", 0.5, "walk");
        let middle = model("middle", "owner", 3.0, "sit");
        let top = model("top", "middle", 2.0, "");
        let cloak = model("cloak", "NULL", 1.0, "");
        let load = |name: &str| match name {
            "owner" => Some(owner.clone()),
            "middle" => Some(middle.clone()),
            "top" => Some(top.clone()),
            "cloak" => Some(cloak.clone()),
            _ => None,
        };
        let part = crate::Part { animated: true, ..crate::Part::new("cloak") };
        let preview = Preview { parts: vec![part], ..Preview::model("top") };
        let c = Composed::new(&gpu, &preview, &load).unwrap();
        let bone_x = |animation: &str, i: usize| {
            let instances = c.instances(Some(animation), 0.0, Mat4::IDENTITY);
            instances[i].pose.as_ref().map_or(0.0, |pose| pose[1].w_axis.x)
        };
        assert!((bone_x("walk", 0) - 6.0).abs() < 1e-5, "{}", bone_x("walk", 0));
        assert!((bone_x("sit", 0) - 2.0).abs() < 1e-5, "{}", bone_x("sit", 0));
        assert!((bone_x("walk", 1) - 6.0).abs() < 1e-5, "worn: {}", bone_x("walk", 1));
        let stance = c.stance(Some("walk"), 0.0);
        assert!((stance.base[1].w_axis.x - 6.0).abs() < 1e-5);
    }

    #[test]
    fn a_ray_meets_a_triangle_ahead_of_it() {
        let (a, b, c) = (Vec3::ZERO, Vec3::X, Vec3::Y);
        let down = Vec3::NEG_Z;
        let t = ray_triangle(Vec3::new(0.2, 0.2, 5.0), down, a, b, c).unwrap();
        assert!((t - 5.0).abs() < 1e-5);
        // From behind too (a model's faces are picked from either side).
        assert!(ray_triangle(Vec3::new(0.2, 0.2, -5.0), Vec3::Z, a, b, c).is_some());
        // Beside it, behind the origin, and along its plane: nothing.
        assert!(ray_triangle(Vec3::new(0.8, 0.8, 5.0), down, a, b, c).is_none());
        assert!(ray_triangle(Vec3::new(0.2, 0.2, -5.0), down, a, b, c).is_none());
        assert!(ray_triangle(Vec3::new(-1.0, 0.2, 0.0), Vec3::X, a, b, c).is_none());
        assert_eq!(ray_box(Vec3::new(0.5, 0.5, 5.0), down, Vec3::ZERO, Vec3::ONE), Some(4.0));
        assert_eq!(ray_box(Vec3::new(0.5, 0.5, 0.5), down, Vec3::ZERO, Vec3::ONE), Some(0.0));
        assert_eq!(ray_box(Vec3::new(2.0, 0.5, 5.0), down, Vec3::ZERO, Vec3::ONE), None);
        assert_eq!(ray_box(Vec3::new(0.5, 0.5, -1.0), down, Vec3::ZERO, Vec3::ONE), None);
    }

    /// A standing idle missing falls back to the other; a placeable's
    /// state missing does not: a corpse placeable on a creature's
    /// supermodel (`pause1`, no `default`) lies in its rest pose.
    #[test]
    fn only_a_standing_idle_falls_back_to_another() {
        use super::playing;
        use mg_mdl::Animation;
        let anims: Vec<Animation> = ["pause1", "deadfnt"]
            .map(|n| Animation { name: n.into(), ..Default::default() })
            .to_vec();
        let find = |n: &str| anims.iter().find(|a| a.name.eq_ignore_ascii_case(n));
        let name = |a: Option<&Animation>| a.map(|a| a.name.clone());
        assert_eq!(name(playing("default", find)), None);
        assert_eq!(name(playing("open", find)), None);
        assert_eq!(name(playing("deadfnt", find)), Some("deadfnt".into()));
        assert_eq!(name(playing("CPAUSE1", find)), Some("pause1".into()));
        assert_eq!(name(playing("pause1", find)), Some("pause1".into()));
    }

    /// A creature of an animated `tail` node (moved 1 m up over its
    /// `pause1`), wearing as a tail an effect of one emitter and no mesh
    /// (`fx`), keyed as `anims` says, and holding in its right hand an
    /// item (`torch`) whose emitter is keyed in its `equip`, and a helmet
    /// (`helm`) of one emitter.
    fn effect_creature(gpu: &Gpu, fx_anims: &str, scale: f32) -> Option<Composed> {
        let base = "newmodel base\nsetsupermodel base NULL\nclassification character\n\
            beginmodelgeom base\nnode dummy base\n  parent NULL\nendnode\n\
            node dummy tail\n  parent base\n  position 0 -0.2 1\nendnode\n\
            node dummy rhand\n  parent base\n  position 0.3 0 1\nendnode\n\
            node dummy head_g\n  parent base\n  position 0 0 1.7\nendnode\n\
            node trimesh body\n  parent base\n  bitmap NULL\n  verts 3\n    0 0 0\n    0.1 0 0\n    0 0 1\n\
            faces 1\n    0 1 2 1 0 0 0 0\nendnode\n\
            endmodelgeom base\n\
            newanim pause1 base\n  length 2\n  transtime 0\n  animroot base\n\
            node dummy base\n  parent NULL\nendnode\n\
            node dummy tail\n  parent base\n  positionkey 2\n    0 0 -0.2 1\n    2 0 -0.2 3\nendnode\n\
            doneanim pause1 base\ndonemodel base\n";
        let emitter = |model: &str, rest: f32| {
            format!(
                "node emitter jet\n  parent {model}\n  update Fountain\n  render Normal\n\
                 birthrate {rest}\n  lifeExp 1\n  velocity 1\n  sizeStart 0.1\n  sizeEnd 0.1\nendnode\n"
            )
        };
        let model = |name: &str, rest: f32, anims: &str| {
            Model::read(
                format!(
                    "newmodel {name}\nsetsupermodel {name} NULL\nclassification effects\n\
                     beginmodelgeom {name}\nnode dummy {name}\n  parent NULL\nendnode\n{}\
                     endmodelgeom {name}\n{}donemodel {name}\n",
                    emitter(name, rest),
                    anims.replace("MODEL", name)
                )
                .as_bytes(),
            )
            .map(Arc::new)
            .unwrap()
        };
        let keyed = |anim: &str, from: f32, to: f32| {
            format!(
                "newanim {anim} MODEL\n  length 1\n  transtime 0\n  animroot MODEL\n\
                 node dummy MODEL\n  parent NULL\nendnode\nnode emitter jet\n  parent MODEL\n\
                 birthratekey 2\n    0 {from}\n    1 {to}\nendnode\ndoneanim {anim} MODEL\n"
            )
        };
        let base = Arc::new(Model::read(base.as_bytes()).unwrap());
        let fx = model("fx", 0.0, fx_anims);
        let torch = model("torch", 0.0, &keyed("equip", 0.0, 8.0));
        let helm = model("helm", 8.0, &keyed("equip", 8.0, 0.0));
        let load = |name: &str| match name {
            "base" => Some(base.clone()),
            "fx" => Some(fx.clone()),
            "torch" => Some(torch.clone()),
            "helm" => Some(helm.clone()),
            _ => None,
        };
        let tail = crate::Part {
            attach: Some("tail".into()),
            animated: true,
            scale,
            ..crate::Part::new("fx")
        };
        let held =
            crate::Part { attach: Some("rhand".into()), item: true, ..crate::Part::new("torch") };
        let worn =
            crate::Part { attach: Some("head_g".into()), item: true, ..crate::Part::new("helm") };
        let preview = Preview {
            parts: vec![tail, held, worn],
            idle: Some("pause1".into()),
            ..Preview::model("base")
        };
        Composed::new(gpu, &preview, &load)
    }

    /// A held item is posed by its own animation of the name asked, else
    /// its `default` (a sling's cords gathered, a whip's lash coiled, as
    /// the client's: `batch10_held_skin`), else at rest.
    #[test]
    fn a_held_item_plays_its_own_animation_or_its_default() {
        let Some(gpu) = crate::test_gpu() else { return };
        let base = "newmodel base\nsetsupermodel base NULL\nclassification character\n\
            beginmodelgeom base\nnode dummy base\n  parent NULL\nendnode\n\
            node dummy rhand\n  parent base\n  position 0 0 1\nendnode\n\
            endmodelgeom base\ndonemodel base\n";
        let tip_at = |anim: &str, z: f32| {
            format!(
                "newanim {anim} whip\n  length 1\n  transtime 0\n  animroot whip\n\
                 node dummy whip\n  parent NULL\nendnode\nnode dummy tip\n  parent whip\n\
                 positionkey 2\n    0 0 0 {z}\n    1 0 0 {z}\nendnode\ndoneanim {anim} whip\n"
            )
        };
        let whip = |anims: &str| {
            let text = format!(
                "newmodel whip\nsetsupermodel whip NULL\nclassification character\n\
                 beginmodelgeom whip\nnode dummy whip\n  parent NULL\nendnode\n\
                 node dummy tip\n  parent whip\n  position 0 0 0.5\nendnode\n\
                 endmodelgeom whip\n{anims}donemodel whip\n"
            );
            Arc::new(Model::read(text.as_bytes()).unwrap())
        };
        let base = Arc::new(Model::read(base.as_bytes()).unwrap());
        let tip = |item: Arc<Model>, asked: &str| {
            let load = |name: &str| match name {
                "base" => Some(base.clone()),
                "whip" => Some(item.clone()),
                _ => None,
            };
            let held = crate::Part {
                attach: Some("rhand".into()),
                item: true,
                ..crate::Part::new("whip")
            };
            let preview = Preview {
                parts: vec![held],
                idle: Some("pause1".into()),
                ..Preview::model("base")
            };
            let c = Composed::new(&gpu, &preview, &load).unwrap();
            let pose = c.sample(Some(asked), 0.5);
            pose.parts[0].as_ref().map(|n| n.nodes[1].w_axis.z)
        };
        let both = whip(&(tip_at("default", 2.0) + &tip_at("1hreadyr", 3.0)));
        assert_eq!(tip(both.clone(), "pause1"), Some(2.0), "its default where it has no pause1");
        assert_eq!(tip(both, "1hreadyr"), Some(3.0), "its own of the name");
        assert_eq!(tip(whip(""), "pause1"), None, "none: at rest");
    }

    /// The birthrate an [`Emitting`]'s emitter has as it is keyed.
    fn birthrate(e: &Emitting<'_>, clock: f32) -> f32 {
        let t = e.held_at.unwrap_or(clock);
        let keyed = e.animation.and_then(|a| {
            let node = a.nodes.iter().find(|n| n.name == "jet")?;
            let c = node.controllers.iter().find(|c| c.name == "birthrate")?;
            mg_render::anim::sample(c, mg_render::anim::time_in(a, t)).first().copied()
        });
        keyed.unwrap_or_else(|| {
            let fx = e.model.nodes.iter().find(|n| n.name == "jet").unwrap();
            fx.value("birthrate").and_then(|v| v.first().copied()).unwrap_or(0.0)
        })
    }

    /// The parts' emitters are simulated where the parts hang, as the
    /// client runs them (`client_render/part_emitters.rs`): a tail's
    /// follows its node as the base's animation moves it, at the part's
    /// scale; a held item's stands as its `equip` ends; a helmet's as its
    /// model has it.
    #[test]
    fn a_part_s_emitters_hang_where_the_part_does() {
        let Some(gpu) = crate::test_gpu() else { return };
        let c = effect_creature(&gpu, "", 3.0).unwrap();
        assert!(c.emits());
        assert_eq!(c.emitting_sources().collect::<Vec<_>>(), vec![1, 2, 3]);
        let at = |t: f32| {
            let e = c.emitting(Some("pause1"), t);
            let tail = e.iter().find(|e| e.source == 1).unwrap();
            let fx = tail.model.nodes.iter().position(|n| n.name == "jet").unwrap();
            tail.transform * tail.pose[fx]
        };
        // (Up the tail's node with the pause, at the part's scale.)
        let (start, half) = (at(0.0), at(1.0));
        assert!(start.w_axis.truncate().abs_diff_eq(Vec3::new(0.0, -0.2, 1.0), 1e-4), "{start}");
        assert!(half.w_axis.truncate().abs_diff_eq(Vec3::new(0.0, -0.2, 2.0), 1e-4), "{half}");
        assert!((start.x_axis.length() - 3.0).abs() < 1e-4, "{start}");
        let all = c.emitting(Some("pause1"), 0.5);
        // A tail without the animation: as its model has it.
        let tail = &all[0];
        assert!(tail.animation.is_none() && tail.held_at.is_none());
        // The torch: its `equip`, as it ends (8); the helmet: at rest (8).
        let torch = &all[1];
        assert_eq!(torch.animation.map(|a| a.name.as_str()), Some("equip"));
        assert_eq!(torch.held_at, Some(1.0));
        assert!((birthrate(torch, 0.5) - 8.0).abs() < 1e-4);
        let helm = &all[2];
        assert!(helm.animation.is_none());
        assert!((birthrate(helm, 0.5) - 8.0).abs() < 1e-4);
        assert!(helm.transform.w_axis.truncate().abs_diff_eq(Vec3::new(0.0, 0.0, 1.7), 1e-4));
        // A preview with no emitter anywhere has none to give.
        let plain = Preview::model("base");
        let base = Arc::new(skeleton());
        let none = Composed::new(&gpu, &plain, &|_| Some(base.clone())).unwrap();
        assert!(!none.emits() && none.emitting(None, 0.0).is_empty());
    }

    /// A tail's emitters are keyed by its own animation of the name the
    /// creature plays, else its own `default`; an effect's others
    /// (`duration`) play no part (the client: `mg_tailkey`, CEP's
    /// `fx_lavaspurt` and `vdr_smoke`).
    #[test]
    fn a_tail_s_emitters_play_its_own_animation_or_its_default() {
        let Some(gpu) = crate::test_gpu() else { return };
        let keyed = |anim: &str| {
            format!(
                "newanim {anim} MODEL\n  length 1\n  transtime 0\n  animroot MODEL\n\
                 node dummy MODEL\n  parent NULL\nendnode\nnode emitter jet\n  parent MODEL\n\
                 birthratekey 2\n    0 6\n    1 6\nendnode\ndoneanim {anim} MODEL\n"
            )
        };
        let tail_keys = |anims: &str| {
            let c = effect_creature(&gpu, anims, 1.0).unwrap();
            let e = c.emitting(Some("pause1"), 0.5);
            (e[0].animation.map(|a| a.name.clone()), birthrate(&e[0], 0.5))
        };
        assert_eq!(tail_keys(&keyed("pause1")), (Some("pause1".into()), 6.0));
        let both = keyed("pause1") + &keyed("default");
        assert_eq!(tail_keys(&both).0.as_deref(), Some("pause1"));
        assert_eq!(tail_keys(&keyed("default")), (Some("default".into()), 6.0));
        assert_eq!(tail_keys(&keyed("duration")), (None, 0.0));
    }

    /// A torch-bearer as the client draws him (`part_emitters_torch_light`):
    /// his overlay (`torchl`) moves the nodes it keys over his idle, which
    /// keys the others, and an animated part's (a robe's arm bone) with
    /// them, but not at rest; his light is the effect model's light node
    /// as its animation ends (the color 1.75, 1.5, 1 and radius 13.3 of
    /// `fx_light_clr`'s `Yello_20m`), at his `headconjure` and the offset
    /// from it, casting shadows as the effect says. An effect whose model
    /// is missing gives no light.
    #[test]
    fn a_torch_bearer_raises_his_arm_and_lights_around_him() {
        let Some(gpu) = crate::test_gpu() else { return };
        let key = |anim: &str, node: &str, z: f32| {
            format!(
                "newanim {anim} base\n  length 2\n  transtime 0\n  animroot base\n\
                 node dummy base\n  parent NULL\nendnode\n\
                 node dummy {node}\n  parent base\n  positionkey 2\n    0 0 0 {z}\n    2 0 0 {z}\n\
                 endnode\ndoneanim {anim} base\n"
            )
        };
        let base = format!(
            "newmodel base\nsetsupermodel base NULL\nclassification character\n\
             beginmodelgeom base\nnode dummy base\n  parent NULL\nendnode\n\
             node dummy lhand\n  parent base\n  position 0 0 1\nendnode\n\
             node dummy head_g\n  parent base\n  position 0 0 1.5\nendnode\n\
             node dummy headconjure\n  parent base\n  position 0 0.1 2\nendnode\n\
             endmodelgeom base\n{}{}donemodel base\n",
            key("pause1", "head_g", 1.6),
            key("torchl", "lhand", 1.8),
        );
        let robe = "newmodel robe\nsetsupermodel robe NULL\nclassification character\n\
            beginmodelgeom robe\nnode dummy robe\n  parent NULL\nendnode\n\
            node dummy lhand\n  parent robe\n  position 0 0 1\nendnode\n\
            endmodelgeom robe\ndonemodel robe\n";
        let fx = "newmodel fx\nsetsupermodel fx NULL\nclassification effect\n\
            beginmodelgeom fx\nnode dummy fx\n  parent NULL\nendnode\n\
            node light glow\n  parent fx\n  position 0 0 0\n  radius 50\n  color 0 0 0\n\
              shadow 0\nendnode\nendmodelgeom fx\n\
            newanim Yello_20m fx\n  length 0.3\n  transtime 0\n  animroot fx\n\
            node dummy fx\n  parent NULL\nendnode\n\
            node light glow\n  parent fx\n  colorkey 1\n    0.3 1.75 1.5 1\n\
              radiuskey 2\n    0 0\n    0.3 13.3\nendnode\ndoneanim Yello_20m fx\n\
            donemodel fx\n";
        let read = |text: &str| Arc::new(Model::read(text.as_bytes()).unwrap());
        let (base, robe, fx) = (read(&base), read(robe), read(fx));
        let load = |name: &str| match name {
            "base" => Some(base.clone()),
            "robe" => Some(robe.clone()),
            "fx" => Some(fx.clone()),
            _ => None,
        };
        let light = crate::EffectLight {
            model: "fx".into(),
            animation: "yello_20m".into(),
            shadows: true,
            attach: Some("headconjure".into()),
            offset: Vec3::new(0.0, 0.75, 0.6),
        };
        let preview = Preview {
            parts: vec![crate::Part { animated: true, ..crate::Part::new("robe") }],
            idle: Some("pause1".into()),
            overlay: Some(crate::TORCH_OVERLAY.into()),
            effect_lights: vec![light.clone()],
            ..Preview::model("base")
        };
        let c = Composed::new(&gpu, &preview, &load).unwrap();
        let z = |pose: &[Mat4], i: usize| pose[i].w_axis.z;
        let drawn = c.instances(c.idle.as_deref(), 0.5, Mat4::IDENTITY);
        let base_pose = drawn[0].pose.as_ref().unwrap();
        assert_eq!((z(base_pose, 1), z(base_pose, 2)), (1.8, 1.6), "the arm up, the idle kept");
        assert_eq!(z(drawn[1].pose.as_ref().unwrap(), 1), 1.8, "the robe's arm with it");
        let rest = c.instances(None, 0.0, Mat4::IDENTITY);
        assert_eq!(z(rest[0].pose.as_ref().unwrap(), 1), 1.0, "at rest, none");
        // Without the overlay, the arm down.
        let plain = Preview { overlay: None, ..preview.clone() };
        let p = Composed::new(&gpu, &plain, &load).unwrap();
        let drawn = p.instances(p.idle.as_deref(), 0.5, Mat4::IDENTITY);
        assert_eq!(z(drawn[0].pose.as_ref().unwrap(), 1), 1.0);
        // The light, ahead of and above `headconjure`.
        let at = Mat4::from_translation(Vec3::new(10.0, 0.0, 0.0));
        let lights = c.point_lights(at);
        assert_eq!(lights.len(), 1, "{lights:?}");
        let l = lights[0];
        assert!(l.position.abs_diff_eq(Vec3::new(10.0, 0.85, 2.6), 1e-5), "{l:?}");
        let linear = (Vec3::new(1.75, 1.5, 1.0) / 1.75).powf(2.2);
        assert!(l.color.abs_diff_eq(linear, 1e-5) && (l.cutoff - 13.3 * 2.0 * 1.75).abs() < 1e-3);
        assert!(l.casts_shadows);
        assert_eq!(c.part_point_lights(at), lights, "a light of its own, not its base model's");
        let missing = crate::EffectLight { model: "none".into(), ..light };
        let none = Preview { effect_lights: vec![missing], ..preview };
        assert!(Composed::new(&gpu, &none, &load).unwrap().point_lights(at).is_empty());
    }
}

#[cfg(test)]
mod framing_tests {
    use super::*;

    /// A long thing (a dragon's length, 8 m by 1 by 1) seen from its side
    /// is framed nearer than a ball around its box, and every corner of
    /// it is in the view, one at its edge.
    #[test]
    fn a_long_thing_is_framed_tightly() {
        let mut points = Vec::new();
        for c in 0..8 {
            let pick = |bit: i32, low: f32, high: f32| if c & bit == 0 { low } else { high };
            points.push(Vec3::new(pick(1, -4.0, 4.0), pick(2, -0.5, 0.5), pick(4, 0.0, 1.0)));
        }
        let (yaw, pitch) = (-std::f32::consts::FRAC_PI_2, 20f32.to_radians());
        let fov = mg_render::Camera::orbit(Vec3::ZERO, 1.0, yaw, pitch).fov_y;
        let (target, distance) = framed_on(&points, (yaw, pitch), fov, 1.0).unwrap();
        let ball = (Vec3::new(8.0, 1.0, 1.0).length() * 0.5) / (fov * 0.5).sin();
        assert!(distance < ball, "{distance} against {ball}");
        let camera = mg_render::Camera::orbit(target, distance, yaw, pitch);
        let clip = camera.projection(1.0) * camera.view();
        let edge = points.iter().fold(0.0f32, |most, p| {
            let p = clip.project_point3(*p);
            assert!(p.x.abs() <= 1.0 + 1e-4 && p.y.abs() <= 1.0 + 1e-4, "{p:?} in the view");
            most.max(p.x.abs()).max(p.y.abs())
        });
        assert!(edge > 0.99, "one at the edge: {edge}");
        assert_eq!(framed_on(&[], (yaw, pitch), fov, 1.0), None);
    }
}

#[cfg(test)]
mod pose_tests {
    use super::*;

    /// A body (`base`, a `bone` and a `body` mesh) whose `walk` moves the
    /// bone to x = 0 and `run` to x = 2 (turned a quarter about z), whose
    /// `open` fades the mesh (`alpha`) and whose `default` stands still;
    /// wearing a robe (an animated part of a `bone` of its own).
    fn body(gpu: &Gpu, idle: &str) -> Composed {
        let key = |anim: &str, x: f32, turn: f32, extra: &str| {
            format!(
                "newanim {anim} base\n  length 1\n  transtime 0.5\n  animroot base\n\
                 node dummy base\n  parent NULL\nendnode\n\
                 node dummy bone\n  parent base\n  positionkey 2\n    0 {x} 0 1\n    1 {x} 0 1\n\
                 orientationkey 1\n    0 0 0 1 {turn}\nendnode\n{extra}doneanim {anim} base\n"
            )
        };
        let fade = "node trimesh body\n  parent base\n  alphakey 2\n    0 1\n    1 0\nendnode\n";
        let base = format!(
            "newmodel base\nsetsupermodel base NULL\nclassification character\n\
             beginmodelgeom base\nnode dummy base\n  parent NULL\nendnode\n\
             node dummy bone\n  parent base\n  position 0 0 1\nendnode\n\
             node trimesh body\n  parent base\n  bitmap NULL\n  verts 3\n    0 0 0\n    0.1 0 0\n    0 0 1\n\
             faces 1\n    0 1 2 1 0 0 0 0\nendnode\n\
             endmodelgeom base\n{}{}{}{}donemodel base\n",
            key("walk", 0.0, 0.0, ""),
            key("run", 2.0, std::f32::consts::FRAC_PI_2, ""),
            key("open", 0.0, 0.0, fade),
            key("default", 0.0, 0.0, ""),
        );
        let robe = "newmodel robe\nsetsupermodel robe NULL\nclassification character\n\
            beginmodelgeom robe\nnode dummy robe\n  parent NULL\nendnode\n\
            node dummy bone\n  parent robe\n  position 0 0 1\nendnode\n\
            endmodelgeom robe\ndonemodel robe\n";
        let read = |text: &str| Arc::new(Model::read(text.as_bytes()).unwrap());
        let (base, robe) = (read(&base), read(robe));
        let load = |name: &str| match name {
            "base" => Some(base.clone()),
            "robe" => Some(robe.clone()),
            _ => None,
        };
        let preview = Preview {
            parts: vec![crate::Part { animated: true, ..crate::Part::new("robe") }],
            idle: Some(idle.into()),
            ..Preview::model("base")
        };
        Composed::new(gpu, &preview, &load).unwrap()
    }

    fn gpu() -> Option<Gpu> {
        crate::test_gpu()
    }

    /// A flat square (two faces) facing up; with `seam`, an index list
    /// of the same two triangles with the first's corners in another
    /// order, as a seam split leaves one.
    fn square(gpu: &Gpu, seam: bool) -> Composed {
        let text = "newmodel sq\nsetsupermodel sq NULL\nclassification character\n\
            beginmodelgeom sq\nnode dummy sq\n  parent NULL\nendnode\n\
            node trimesh plane\n  parent sq\n  bitmap NULL\n  verts 4\n    0 0 0\n    1 0 0\n    1 1 0\n    0 1 0\n\
            faces 2\n    0 1 2 1 0 0 0 0\n    0 2 3 1 0 0 0 0\nendnode\n\
            endmodelgeom sq\ndonemodel sq\n";
        let mut model = Model::read(text.as_bytes()).unwrap();
        if seam {
            for node in &mut model.nodes {
                if let mg_mdl::NodeKind::Mesh(m) = &mut node.kind {
                    m.drawn = vec![[1, 2, 0], [0, 2, 3]];
                }
            }
        }
        let model = Arc::new(model);
        let load = |name: &str| (name == "sq").then(|| model.clone());
        Composed::new(gpu, &Preview::model("sq"), &load).unwrap()
    }

    /// A mesh with an index list is drawn by the list alone: a ray
    /// crosses each of its surfaces once, and it shows as much as the
    /// same mesh without one.
    #[test]
    fn faces_with_an_index_list_are_counted_once() {
        let Some(gpu) = gpu() else { return };
        let (plain, seam) = (square(&gpu, false), square(&gpu, true));
        let up = Vec3::new(0.25, 0.75, 1.0);
        for c in [&plain, &seam] {
            let stance = c.stance(None, 0.0);
            let crossings = c.ray_crossings_in(&stance, up, Vec3::NEG_Z);
            assert_eq!(crossings.len(), 1, "{crossings:?}");
        }
        let area = |c: &Composed| c.seen_area(Vec3::Z);
        assert!((area(&plain) - 1.0).abs() < 1e-5, "{}", area(&plain));
        assert_eq!(area(&seam), area(&plain));
    }

    /// What an instance draws: its place, its nodes, and whether its
    /// meshes' state is played.
    fn drawn(instances: &[Instance]) -> Vec<(Mat4, Option<Vec<Mat4>>, bool)> {
        (instances.iter())
            .map(|i| (i.transform, i.pose.as_deref().cloned(), i.state.is_some()))
            .collect()
    }

    /// `instances` is `instances_posed` of `sample`, whatever is asked; and
    /// a stance is what is drawn.
    #[test]
    fn instances_are_the_sample_drawn() {
        let Some(gpu) = gpu() else { return };
        let c = body(&gpu, "walk");
        let at = Mat4::from_translation(Vec3::new(3.0, 1.0, 0.0));
        for asked in [Some("walk"), Some("run"), Some("open"), Some("nothing"), None] {
            for t in [0.0, 0.25, 1.0, 1.75] {
                let pose = c.sample(asked, t);
                let posed = c.instances_posed(&pose, asked, t, at);
                assert_eq!(drawn(&c.instances(asked, t, at)), drawn(&posed), "{asked:?} {t}");
                let stance = c.stance_posed(&pose);
                assert_eq!(stance.base.as_slice(), pose.base());
                assert_eq!(stance.parts[0].0.as_ref(), posed[1].pose.as_deref(), "{asked:?}");
            }
        }
        // At rest, the robe plays nothing: drawn at rest, as before.
        assert_eq!(c.sample(None, 0.0).parts[0].as_ref().map(|n| n.nodes.len()), None);
        assert!(c.instances(None, 0.0, at)[1].pose.is_none());
        // A pose that is not its own (the default one) is drawn at rest.
        let rest = c.instances_posed(&Pose::default(), None, 0.0, at);
        assert_eq!(drawn(&rest), drawn(&c.instances(None, 0.0, at)));
    }

    /// [`body`] wearing a cape: a dangly mesh of a robe's `bone`, fixed at
    /// its top and free at its foot (constraints 0, 255, 255).
    fn caped(gpu: &Gpu) -> Composed {
        let base = body(gpu, "default");
        let robe = "newmodel cape\nsetsupermodel cape NULL\nclassification character\n\
            beginmodelgeom cape\nnode dummy cape\n  parent NULL\nendnode\n\
            node dummy bone\n  parent cape\n  position 0 0 1\nendnode\n\
            node danglymesh flag\n  parent bone\n  bitmap NULL\n  displacement 1\n  \
            tightness 3\n  period 4\n  verts 3\n    0 0 0\n    0.1 0 0\n    0 0 -1\n\
            faces 1\n    0 1 2 1 0 0 0 0\n  constraints 3\n    0\n    128\n    128\nendnode\n\
            endmodelgeom cape\ndonemodel cape\n";
        let models: Vec<Arc<Model>> = std::iter::once(base.base.gpu.model.clone())
            .chain([Arc::new(Model::read(robe.as_bytes()).unwrap())])
            .collect();
        let load = |name: &str| models.iter().find(|m| m.name == name).cloned();
        let preview = Preview {
            parts: vec![crate::Part { animated: true, ..crate::Part::new("cape") }],
            idle: Some("default".into()),
            ..Preview::model("base")
        };
        Composed::new(gpu, &preview, &load).unwrap()
    }

    /// A cape's dangly mesh swings as its wearer's animation moves the
    /// node it hangs from, not as the wearer moves through the world (as
    /// the test strips showed, where none could be told): its foot (constraint 128) lags behind and swings
    /// back, within its reach, its top (0) fixed; at rest it is drawn as
    /// the pose has it, as a look without one always is; a swing of
    /// another look draws nothing of its own.
    #[test]
    fn a_cape_swings_as_its_wearer_s_animation_moves_it_and_rests_as_posed() {
        let Some(gpu) = gpu() else { return };
        let (c, plain) = (caped(&gpu), body(&gpu, "default"));
        assert!(c.swings() && !plain.swings());
        // (`run` has the cape's bone 2 m east of where `walk` has it.)
        let (walk, run) = (c.sample(Some("walk"), 0.0), c.sample(Some("run"), 0.0));
        let at = |x: f32| Mat4::from_translation(Vec3::new(x, 0.0, 0.0));
        let mut swing = Swing::default();
        let drawn_as_posed = |swing: &Swing, pose: &Pose, x: f32| {
            let posed = c.instances_posed(pose, None, 0.0, at(x));
            let swung = c.instances_swung(pose, swing, None, 0.0, at(x));
            drawn(&posed) == drawn(&swung) && swung.iter().all(|i| i.state.is_none())
        };
        // Not stepped: drawn as posed.
        assert!(drawn_as_posed(&swing, &walk, 0.0));
        c.swing(&mut swing, &walk, 1.0 / 60.0, Vec3::ZERO);
        assert!(!swing.swung() && drawn_as_posed(&swing, &walk, 0.0));
        // Carried 5 m through the world at once: nothing swings.
        c.swing(&mut swing, &walk, 1.0 / 60.0, Vec3::ZERO);
        assert!(!swing.swung() && drawn_as_posed(&swing, &walk, 5.0));
        // Its animation moves the bone: the foot is left behind, the top
        // fixed, within the foot's reach (1 × (1 − 128 / 255) m).
        c.swing(&mut swing, &run, 1.0 / 60.0, Vec3::ZERO);
        assert!(swing.swung() && swing.max_offset() > 0.0);
        assert!(swing.max_offset() <= 1.0 - 128.0 / 255.0 + 1e-4, "{}", swing.max_offset());
        let swung = c.instances_swung(&run, &swing, None, 0.0, at(5.0));
        let cape = swung[1].state.as_ref().expect("the cape's vertices");
        let v = cape.meshes[0].vertices.as_ref().expect("swung");
        assert!(Vec3::from(v[0].pos).length() < 1e-4, "the top is fixed: {:?}", v[0].pos);
        assert!(Vec3::from(v[2].pos).distance(Vec3::new(0.0, 0.0, -1.0)) > 1e-3, "{:?}", v[2].pos);
        assert!(swung[0].state.is_none(), "the body has no dangly mesh");
        // Held there, it comes to rest and is drawn as posed again.
        for _ in 0..1200 {
            c.swing(&mut swing, &run, 1.0 / 60.0, Vec3::ZERO);
        }
        assert!(!swing.swung() && drawn_as_posed(&swing, &run, 5.0));
        // A look without dangly meshes leaves a swing as it is, and a
        // swing of another look draws nothing of its own.
        let mut other = Swing::default();
        plain.swing(&mut other, &plain.sample(None, 0.0), 0.1, Vec3::ZERO);
        assert!(!other.swung() && other.models.is_empty());
        c.swing(&mut swing, &walk, 1.0 / 60.0, Vec3::ZERO);
        assert!(swing.swung());
        let theirs = plain.instances_swung(&plain.sample(None, 0.0), &swing, None, 0.0, at(3.0));
        assert!(theirs.iter().all(|i| i.state.is_none()));
        // Settled, it starts again on its meshes.
        swing.settle();
        assert!(!swing.swung());
    }

    /// A swung cape is drawn where it swings, wherever its wearer stands,
    /// and at rest its picture is the posed one's, byte for byte.
    #[test]
    fn a_swung_cape_is_drawn_where_it_swings_and_at_rest_as_posed() {
        use mg_render::{AreaLight, Camera, NoAssets, Renderer, Scene};
        let Some(gpu) = gpu() else { return };
        let c = caped(&gpu);
        let (walk, run) = (c.sample(Some("walk"), 0.0), c.sample(Some("run"), 0.0));
        let at = Mat4::from_translation(Vec3::new(-2.0, 0.0, 0.0));
        let mut r = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm, 4);
        // (`run` turns the cape's bone a quarter: the cape hangs in the
        // plane x = 0, facing west. Seen from the south-west, not edge on
        // from the south, as it was when the cape was not drawn at all and
        // the test counted the background's rounding, 76 or 77 for 0.3 by
        // the GPU; the foot lags west, across the picture.)
        let camera =
            Camera::orbit(Vec3::new(0.0, 0.0, 0.5), 2.5, -0.75 * std::f32::consts::PI, 0.0);
        let mut picture = |instances: Vec<Instance>| {
            let scene = Scene {
                instances,
                area: AreaLight::default(),
                background: [0.2, 0.25, 0.3],
                ..Default::default()
            };
            r.render_image(&gpu, &NoAssets, &scene, &camera, 128, 128).data
        };
        let empty = picture(Vec::new());
        let posed = picture(c.instances_posed(&run, None, 0.0, at));
        let drawn = posed.chunks(4).zip(empty.chunks(4)).filter(|(a, b)| a != b).count();
        assert!(drawn > 100, "the cape is drawn: {drawn} pixels");
        let mut swing = Swing::default();
        c.swing(&mut swing, &walk, 1.0 / 60.0, Vec3::ZERO);
        c.swing(&mut swing, &run, 1.0 / 60.0, Vec3::ZERO);
        let swung = picture(c.instances_swung(&run, &swing, None, 0.0, at));
        let differ = posed.chunks(4).zip(swung.chunks(4)).filter(|(a, b)| a != b).count();
        assert!(differ > 20, "the swung cape is drawn elsewhere: {differ} pixels differ");
        for _ in 0..1200 {
            c.swing(&mut swing, &run, 1.0 / 60.0, Vec3::ZERO);
        }
        assert!(!swing.swung());
        assert!(picture(c.instances_swung(&run, &swing, None, 0.0, at)) == posed, "at rest");
    }

    /// An animation is bound to a model's nodes once and kept, the pose
    /// what binding it at each call made (the animated objects proposal's
    /// M3); and the idle's start is posed once (what holds still is drawn
    /// in it), the same pose as made anew.
    #[test]
    fn bindings_and_the_idle_s_start_are_made_once() {
        let Some(gpu) = gpu() else { return };
        let c = body(&gpu, "walk");
        let kept = |p: &Placed| p.bindings.0.read().unwrap().len();
        for t in [0.25, 0.5, 0.75] {
            let pose = c.sample(Some("run"), t);
            let model = &c.base.gpu.model;
            let run = c.base.animation("run").unwrap();
            let unbound = anim::compose(model, &anim::locals_scaled(model, run, t, 1.0));
            assert_eq!(pose.base(), unbound.as_slice(), "{t}");
            let robe = &c.parts[0].gpu.model;
            let worn = anim::compose(robe, &anim::locals_worn(robe, run, t, 1.0));
            assert_eq!(pose.parts[0].as_ref().unwrap().nodes.as_slice(), worn.as_slice());
        }
        assert_eq!((kept(&c.base), kept(&c.parts[0])), (1, 1), "run bound once, for each");
        c.sample(Some("walk"), 0.5);
        assert_eq!((kept(&c.base), kept(&c.parts[0])), (2, 2));
        let (a, b) = (c.sample(Some("walk"), 0.0), c.sample(Some("walk"), 0.0));
        assert!(Arc::ptr_eq(&a.base.nodes, &b.base.nodes), "the start kept");
        assert_eq!(a.base(), c.sampled_anew(Some("walk"), 0.0).base());
        // (Its base's `walk` stands still, kept as a static idle: its robe is
        // posed anew.)
        let robe = |p: &Pose| p.parts[0].as_ref().unwrap().nodes.clone();
        let (a, b) = (c.sample(Some("walk"), 0.5), c.sample(Some("walk"), 0.5));
        assert!(!Arc::ptr_eq(&robe(&a), &robe(&b)), "other times posed anew");
        let (a, b) = (c.sample(Some("run"), 0.0), c.sample(Some("run"), 0.0));
        assert!(!Arc::ptr_eq(&a.base.nodes, &b.base.nodes), "not the idle: posed anew");
    }

    /// Halfway from `walk` into `run`, each node is halfway relative to
    /// its parent: the bone at x = 1, turned an eighth; the robe's bone
    /// with it. The ends are the poses themselves.
    #[test]
    fn a_blend_halfway_is_halfway_for_the_base_and_its_parts() {
        let Some(gpu) = gpu() else { return };
        let c = body(&gpu, "walk");
        let (walk, run) = (c.sample(Some("walk"), 0.5), c.sample(Some("run"), 0.5));
        let half = c.blend(&walk, &run, 0.5);
        let bone = |p: &Pose| p.base()[1];
        let robe = |p: &Pose| p.parts[0].as_ref().unwrap().nodes[1];
        for (what, m) in [("base", bone(&half)), ("robe", robe(&half))] {
            assert!(m.w_axis.truncate().abs_diff_eq(Vec3::new(1.0, 0.0, 1.0), 1e-5), "{what} {m}");
            let turned = m.transform_vector3(Vec3::X);
            let eighth = std::f32::consts::FRAC_PI_4;
            assert!(turned.abs_diff_eq(Vec3::new(eighth.cos(), eighth.sin(), 0.0), 1e-5), "{what}");
        }
        assert_eq!(bone(&c.blend(&walk, &run, 0.0)), bone(&walk));
        assert_eq!(bone(&c.blend(&walk, &run, 1.0)), bone(&run));
        // From nothing drawn yet (the default pose): from rest, the bone at
        // x = 0; a part at rest on one side blends from its rest.
        let from_rest = c.blend(&Pose::default(), &run, 0.5);
        assert!(bone(&from_rest).w_axis.truncate().abs_diff_eq(Vec3::new(1.0, 0.0, 1.0), 1e-5));
        let at_rest = c.sample(None, 0.0);
        assert!(robe(&c.blend(&at_rest, &run, 0.5)).w_axis.x > 0.99);
        // Drawn: the blended nodes.
        let drawn = c.instances_posed(&half, Some("run"), 0.5, Mat4::IDENTITY);
        assert_eq!(drawn[0].pose.as_ref().unwrap()[1], bone(&half));
        assert_eq!(drawn[1].pose.as_ref().unwrap()[1], robe(&half));
    }

    /// A player's change is drawn blended from the pose drawn before it,
    /// over the new animation's `transtime` (0.5): a quarter second into
    /// `run`, halfway; then `run` itself.
    #[test]
    fn a_player_s_change_is_drawn_blended() {
        use crate::play::{Mode, Play, Player};
        let Some(gpu) = gpu() else { return };
        let c = body(&gpu, "walk");
        let mut player = Player::new();
        let (mut drawn, mut from, mut changes): (Option<Pose>, Option<Pose>, u64) = (None, None, 0);
        let mut frame = |player: &mut Player, dt: f32| {
            player.step(dt, &|n| c.animation(n), &mut Vec::new());
            if player.changes() != changes {
                changes = player.changes();
                from = drawn.take();
            }
            let to = c.sample(player.animation().or(c.idle.as_deref()), player.time());
            let pose = match (player.blend_weight(), &from) {
                (Some(f), Some(from)) => c.blend(from, &to, f),
                _ => to,
            };
            drawn = Some(pose.clone());
            pose.base()[1].w_axis.x
        };
        assert_eq!(frame(&mut player, 0.1), 0.0, "walking, in its idle");
        player.play(Play::new("run", Mode::Loop));
        assert!((frame(&mut player, 0.25) - 1.0).abs() < 1e-5, "halfway into the run");
        assert!((frame(&mut player, 0.25) - 2.0).abs() < 1e-5, "running");
    }

    /// The keys of the base's meshes are played with whatever plays, not
    /// only the idle: a door or a placeable opening fades what its `open`
    /// fades. An idle that keys none plays none.
    #[test]
    fn the_mesh_state_follows_what_plays() {
        let Some(gpu) = gpu() else { return };
        let c = body(&gpu, "default");
        let state = |asked: Option<&str>| c.instances(asked, 0.5, Mat4::IDENTITY)[0].state.clone();
        assert!(state(Some("open")).is_some(), "open fades the body");
        assert!(state(Some("default")).is_none() && state(Some("walk")).is_none());
        assert!(state(None).is_none());
        // And an idle that keys them, as before.
        let opened = body(&gpu, "open");
        assert!(opened.instances(Some("open"), 0.5, Mat4::IDENTITY)[0].state.is_some());
        // Its lookup: the idle for `None`, `None` for what it lacks.
        assert_eq!(c.animation(None).map(|a| a.name.as_str()), Some("default"));
        assert_eq!(c.animation(Some("RUN")).map(|a| a.transtime), Some(0.5));
        assert!(c.animation(Some("nothing")).is_none());
    }
}
