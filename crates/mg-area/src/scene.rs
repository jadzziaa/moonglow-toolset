//! An area's models on the GPU and the renderer's scene at a moment.
//!
//! Tiles play `tiledefault`, then `day` or `night`, then each animation
//! loop the ARE enables, together (a later one's keys win); their main
//! lights take lightcolor.2da colours, and their source lights are
//! `fx_flame01` playing the animation named by the value, at the tile's
//! `sl1`/`sl2` node. Objects stand in their previews' idle animation.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;

use glam::{Mat4, Vec3};
use mg_core::ResType;
use mg_mdl::{Animation, Model};
use mg_preview::compose::Composed;
use mg_render::anim;
use mg_render::scene::{AreaLight, Fog, Instance, PointLight, Scene};
use mg_render::{Gpu, GpuModel};
use mg_rules::GameData;

use crate::grass::GrassLook;
pub use crate::grass_view::Sight;
use crate::grass_view::{ChunkGrass, GrassDraw, Grown, MadeOf, TileGrass};
use crate::live::{Drawn, EffectKey, Live, Notice, ObjectKey};

mod effects;
use crate::walk::Walkmesh;
use crate::{AreaModel, AreaObject, AreaTile, Lighting, ObjectKind, TILE_SIZE};
pub(crate) use effects::{Anchor, ParticleSteps};
pub use effects::{EffectError, Projectile, placed_models};

/// How many objects' particles are simulated in a frame at most (an area
/// of hundreds of torches still draws at once): those nearest the view.
const MAX_PARTICLE_OBJECTS: usize = 256;

/// A flat model no larger than this across (metres) has nothing to see or
/// to click (the game's `dag_invisible`, a square of 0.2 m lying flat):
/// its object is drawn and picked by a marker's box.
const BARE: f32 = 0.5;

/// How thin a model is that lies flat, metres.
const FLAT: f32 = 0.01;

/// Whether a model's box is that of nothing to see: flat and [`BARE`]
/// across at most, or no box at all (a model without a vertex). A small
/// model with some height is something to see: a potion, a gem, a
/// healer's kit is picked by its own box (it was by a marker's, a metre
/// wide, a builder's report).
fn bare((min, max): (Vec3, Vec3)) -> bool {
    let across = max - min;
    !across.is_finite() || across.min_element() < 0.0 || (across.length() < BARE && across.z < FLAT)
}

/// Start a new emitter in full flow. A mist with long-lived particles
/// would otherwise take a quarter of a minute to fill after every edit.
fn warmup(new: bool) -> impl Iterator<Item = f32> {
    const STEP: f32 = 0.25;
    std::iter::repeat_n(STEP, if new { (20.0 / STEP) as usize } else { 0 })
}

/// Simulate emitters on this many tiles nearest the view.
const MAX_PARTICLE_TILES: usize = 128;

/// Of `places` (each an index and where it is), the indices of the `most`
/// nearest `eye`, nearest first: the emitters given particles.
fn nearest(places: impl Iterator<Item = (usize, Vec3)>, eye: Vec3, most: usize) -> Vec<usize> {
    let mut by: Vec<(f32, usize)> = places.map(|(i, p)| (p.distance_squared(eye), i)).collect();
    // (Ties by index: the same ones whatever order they came in.)
    by.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    by.truncate(most);
    by.into_iter().map(|(_, i)| i).collect()
}

/// Static scenery has the same eligibility when drawn and picked.
fn static_placeable(object: &AreaObject) -> bool {
    object.kind == ObjectKind::Placeable && object.is_static
}

/// How to show the area.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct View {
    /// Seconds, for animations.
    pub time: f32,
    pub night: bool,
    pub fog: bool,
    /// Lit by the area's lighting and its lights; else by an even working
    /// light, in which a dark area shows (Aurora's lighting switched off).
    pub lit: bool,
    /// Which kinds of object are drawn, by [`ObjectKind::index`].
    pub show: [bool; 9],
    /// Placed objects play their animations (a creature's idle loop);
    /// else they hold still, as at their start. Tiles animate either way.
    pub animate: bool,
    /// Tiles are drawn without the parts that fade in the game to show a
    /// character behind them (roofs, upper walls, trees' crowns: meshes
    /// with `tilefade` 1), as Aurora's Environment › Fade Geometry leaves
    /// them out; those with 2 and 4, the black caps and strips under and
    /// beside them, stay, as Aurora keeps them (seen on `ttr01_b06_01`'s
    /// `Object654`, 2026-10-30). (The game's tiles have 0, 1, 2 and 4.)
    pub fade: bool,
    /// Grass is drawn wherever this camera sees it ([`Sight`]); `None`:
    /// none.
    pub grass: Option<Sight>,
    /// What the camera sees, for the objects' posing: an object whose box
    /// as it stands, grown to twice its size for what its animations
    /// reach, is wholly out of it is not posed anew. It is drawn still,
    /// so that its shadow falls where it did: a keyed object of
    /// [`crate::Live`] in the pose its last step in sight left it in
    /// ([`AreaScene::step_seen`], given the same), any other as it stands
    /// at its idle's start. Its time runs on, its lights and emitters
    /// with it. `None`: every object is posed.
    pub sight: Option<Sight>,
    /// The sun's or moon's shadows are drawn where the area has them
    /// ([`View::shadows_of`]): cast by tiles, placeables and doors.
    pub shadows: bool,
    /// Creatures cast the sun's or moon's shadows too.
    pub creature_shadows: bool,
    /// Point lights flagged `shadow` cast shadows (`mg_render::LightShadows`),
    /// where [`View::creature_shadows`] are on too ([`View::light_shadows_cast`]).
    pub light_shadows: bool,
    /// The tile border is drawn past the area's edge, as the game client
    /// draws it ([`crate::border`]), the fog's color past it; else nothing
    /// is, as in Aurora.
    pub border: bool,
    /// The area's skybox (and its horizon fade) is drawn around the camera,
    /// as the game draws it; else not, as in Aurora. The tile border
    /// brings it too ([`View::border`]). [`View::of`] draws it.
    pub sky: bool,
    /// How far the game's camera stands from the player it looks at,
    /// metres, as the client keeps it: the distance a script's
    /// `SetCameraFacing(direction, distance, pitch)` gives (or the
    /// player's zoom sets), not the eye a picture is drawn from. The fog
    /// starts as much nearer than at the game's own [`GAME_CAMERA`]
    /// ([`fog_from`]). [`View::of`] gives that.
    ///
    /// A client passes its camera's distance as it has it (the Shard's
    /// `SetCameraFacing(90, 5.5, 84)`: 5.5), whatever eye it fits for
    /// `mg_render::Camera::game` (5.0 m for that one in
    /// `night_fog.rs`, 11 m for 12 in `armourer.rs`): the client's fog
    /// was read back against the script's distance.
    pub camera: f32,
    /// The height of the ground where the camera looks, metres: the
    /// player's feet in the game, the orbit's target in the area view.
    /// The skybox and its horizon fade stand on it, as the client draws
    /// them: a field raised whole by a level (5 m), the player and camera
    /// with it, gives the client the same picture to the pixel, sky and
    /// all (`sky_fog_look` in `client_render`, 2026-11-28), where a sky at
    /// height 0 showed its fade's band 5 m too low. [`View::of`] gives 0.
    pub ground: f32,
    /// The game's player stands here (on the ground) facing this way
    /// (radians, counter-clockwise from east), carrying its vision light
    /// where the area is dim as shown ([`crate::player_light`]): the area
    /// view's Player's Light, at the start location. `None`: no player's
    /// light, as the editor has no player.
    pub player: Option<(Vec3, f32)>,
    /// The script uniforms the game's shaders read
    /// ([`mg_render::ScriptUniforms`]: what `SetShaderUniformFloat`,
    /// `SetShaderUniformInt` and `SetShaderUniformVec` set for the player
    /// who sees the area). `Some`: these, as a client has them from its
    /// server (messages 56.1 to 56.3), and nothing else (a module that
    /// tints its wallpaper sends that itself). `None`: the editor's, as no
    /// server sends any: zero but for the wallpaper's tint the area's GIT
    /// gives (`tdod_wallpaper`, `scriptableVec1`: `mg_rules::tint`).
    pub script_uniforms: Option<mg_render::ScriptUniforms>,
    /// A view through walls to the drawn player, independent of the
    /// player's light and the camera's target. `None` leaves walls intact.
    pub cutaway: Option<mg_render::Cutaway>,
}

impl View {
    /// The area as the toolset first shows it (without fog, as Aurora's
    /// Scene › Fog starts unchecked).
    pub fn of(area: &AreaModel) -> View {
        View {
            time: 0.0,
            night: area.lighting.night_by_default(),
            fog: false,
            lit: true,
            show: [true; 9],
            animate: true,
            fade: false,
            grass: None,
            sight: None,
            shadows: true,
            creature_shadows: true,
            light_shadows: true,
            border: false,
            sky: true,
            camera: GAME_CAMERA,
            ground: 0.0,
            player: None,
            script_uniforms: None,
            cutaway: None,
        }
    }

    /// The sun's or moon's shadows an area lit as `l` shows in this view (cast
    /// by what [`View::shadows`] and [`View::creature_shadows`] say): the sun's
    /// by day, if its Sun Shadows are on, the moon's at night, if its Moon
    /// Shadows are (the client draws none for the other, read from its
    /// pictures: `shadows_look` in `client_render.rs`), as opaque as its
    /// Shadow Opacity; none with the lighting off, or with the view's
    /// shadows switched off.
    pub fn shadows_of(&self, l: &Lighting) -> Option<mg_render::SunShadows> {
        let casting = self.shadows || self.creature_shadows;
        (casting && self.lit && l.sky(self.night).shadows && l.shadow_opacity > 0).then(|| {
            mg_render::SunShadows {
                opacity: f32::from(l.shadow_opacity) / 100.0,
                fade_limit: l.fog_clip,
            }
        })
    }

    /// Whether lights cast shadows with Creature Shadows `creature_shadows`
    /// and Light Shadows `light_shadows`: only where both are on, as the
    /// client's Creature Shadow Detail Off takes the lights' shadows away
    /// too (`docs/research/notes_shaders.md`, the lights' reading of
    /// 2026-10-28). The one rule the scene ([`View::light_shadows_of`]) and
    /// the area view's Shadows menu (Light Shadows grayed out) read.
    pub const fn light_shadows_cast(creature_shadows: bool, light_shadows: bool) -> bool {
        creature_shadows && light_shadows
    }

    /// The lights' shadows an area lit as `l` shows in this view: where
    /// [`View::light_shadows`] asks for them, [`View::creature_shadows`] are
    /// on ([`View::light_shadows_cast`]) and the area has no sun or moon
    /// shadows at the time (as the client: each creature then casts one
    /// from each light that casts them and reaches it, of the one nearest
    /// the player by day and the three by night,
    /// `mg_render::PointLight::casts_shadows`; with the sun's or moon's,
    /// it casts that alone), as opaque as its
    /// Shadow Opacity (measured in `shadows_look`).
    pub fn light_shadows_of(&self, l: &Lighting) -> Option<mg_render::SunShadows> {
        let sky = l.sky(self.night).shadows;
        let asked = Self::light_shadows_cast(self.creature_shadows, self.light_shadows);
        (asked && self.lit && !sky && l.shadow_opacity > 0).then(|| mg_render::SunShadows {
            opacity: f32::from(l.shadow_opacity) / 100.0,
            fade_limit: l.fog_clip,
        })
    }

    pub fn shows(&self, kind: ObjectKind) -> bool {
        self.show[kind.index()]
    }
}

/// The animations a tile plays, by name: [`TILE_ANIMATIONS`]'s indices.
const TILE_ANIMATIONS: [&str; 6] =
    ["tiledefault", "day", "night", "animloop01", "animloop02", "animloop03"];

/// A model with the animations it can play (its own and its supermodels'),
/// bound to its nodes when it is loaded: posing it looks up no names.
#[derive(Debug)]
struct Loaded {
    gpu: Arc<GpuModel>,
    anims: Vec<(String, Arc<Model>)>,
    /// Each of `anims`: where it is in its owner's animations, and its
    /// binding to this model's nodes.
    bound: Vec<Option<(usize, anim::Binding)>>,
    /// The animations of [`TILE_ANIMATIONS`], by their places in `anims`.
    tile: [Option<usize>; 6],
    /// Its source lights' nodes (`…sl1`, `…sl2`).
    sources: [Option<usize>; 2],
}

impl Loaded {
    /// `anims`: [`anim::animations_scaled`]'s, each at the scale it plays
    /// at through the chain of supermodels; `resref`: the resource the
    /// model was read from (a tile's source lights are nodes named after
    /// it or after the model: [`crate::source_light_node`]).
    fn new(resref: &str, gpu: Arc<GpuModel>, anims: Vec<(String, Arc<Model>, f32)>) -> Loaded {
        let model = &gpu.model;
        let at: Vec<Option<usize>> = (anims.iter())
            .map(|(name, owner, _)| {
                owner.animations.iter().position(|a| a.name.eq_ignore_ascii_case(name))
            })
            .collect();
        let found = anims
            .iter()
            .zip(&at)
            .filter_map(|((_, owner, scale), i)| Some((owner.animations.get((*i)?)?, *scale)));
        let mut bindings = anim::Binding::all_scaled(model, found).into_iter();
        let bound = at.iter().map(|i| Some(((*i)?, bindings.next()?))).collect();
        let anims: Vec<(String, Arc<Model>)> = anims.into_iter().map(|(n, m, _)| (n, m)).collect();
        let tile =
            TILE_ANIMATIONS.map(|t| anims.iter().position(|(n, _)| n.eq_ignore_ascii_case(t)));
        let sources = [1, 2].map(|slot| crate::source_light_node(model, resref, slot));
        Loaded { gpu, anims, bound, tile, sources }
    }

    /// The animation at `k` in `anims`, with its binding.
    fn bound_at(&self, k: usize) -> Option<(&Animation, &anim::Binding)> {
        let (i, binding) = self.bound.get(k)?.as_ref()?;
        Some((self.anims[k].1.animations.get(*i)?, binding))
    }

    fn animation(&self, name: &str) -> Option<&Animation> {
        let k = self.anims.iter().position(|(n, _)| n.eq_ignore_ascii_case(name))?;
        self.bound_at(k).map(|(a, _)| a)
    }
}

/// What the tiles of one model playing the same animations share at a
/// moment: its pose (`None`: at rest), what the animations change in its
/// meshes (and Fade Geometry leaves out), its lights before they are
/// placed, and its source lights' nodes (`sl1`, `sl2`).
#[derive(Debug)]
struct PosedTile {
    pose: Option<Arc<Vec<Mat4>>>,
    state: Option<Arc<mg_render::scene::MeshState>>,
    lamps: Vec<anim::Lamp>,
    sources: [Option<usize>; 2],
}

/// A source light's flame at a moment: its pose and its lights.
#[derive(Debug)]
struct PosedFlame {
    pose: Arc<Vec<Mat4>>,
    lamps: Vec<anim::Lamp>,
}

/// What a scene's tiles share (a view at a moment): an area's tiles are
/// of few models, and each tile posed for itself was most of what making
/// a large area's scene cost. Tiles by their model and the animation
/// loops they play; flames by their kind (`None`: there is no such flame).
#[derive(Debug, Default)]
struct Shared {
    tiles: HashMap<(usize, [bool; 3]), Arc<PosedTile>>,
    flames: HashMap<u8, Option<Arc<PosedFlame>>>,
    /// The tiles drawn, and of those the ones playing an animation
    /// ([`SceneCounts`]).
    drawn: usize,
    animated: usize,
}

/// The tiles' part of the scenes, kept from one scene to the next while
/// what it is made of is as it was ([`TilesKey`]): a still tile's
/// instances and lights are copied, and only a tile that moves (its
/// animations, its source lights' flames) is posed anew each scene.
#[derive(Debug, Default)]
struct KeptTiles {
    key: TilesKey,
    /// By tile index.
    tiles: Vec<KeptTile>,
}

#[derive(Debug, Clone, Default)]
enum KeptTile {
    /// Not made yet (not drawn, or hidden).
    #[default]
    Unmade,
    /// Posed anew each scene.
    Moves,
    /// What the tile adds to a scene: its instances and lights.
    Still(Vec<Instance>, Vec<PointLight>),
}

/// What the kept tiles were made of, but the clock: the tiles as the area
/// has them (their models, places, lights, animation loops, textures),
/// the tiles hidden, how many models had failed, and the view's shadows,
/// fade and night. Not the camera, the time or the objects. Not the
/// loaded models or the flame either: they change only in
/// [`AreaScene::update_tiles`] and `update_with`, which let go of the
/// kept tiles (and so of the models they hold) first.
#[derive(Debug, Default)]
struct TilesKey {
    tiles: Vec<AreaTile>,
    hidden: Vec<bool>,
    failed: usize,
    view: (bool, bool, bool),
}

/// Which tiles' models have emitters, and which tiles have a source light
/// lit (a flame to burn), kept from one frame's particles to the next
/// while the tiles are as they were (their loaded models change only
/// where these are let go of, as [`TilesKey`]'s): each frame looked at
/// every node of every tile's model, and every tile's lights.
#[derive(Debug, Default)]
struct KeptEmitters {
    tiles: Vec<AreaTile>,
    /// By tile index, in order.
    emitting: Vec<usize>,
    lit: Vec<usize>,
}

impl KeptEmitters {
    /// Whether they were found for these tiles.
    fn same(&self, tiles: &[AreaTile]) -> bool {
        self.tiles == tiles
    }
}

/// What a scene's tiles are made of now ([`TilesKey`]'s parts, borrowed).
#[derive(Clone, Copy)]
struct TilesNow<'a> {
    tiles: &'a [AreaTile],
    hidden: &'a [bool],
    failed: usize,
    view: &'a View,
}

impl TilesKey {
    fn of(now: TilesNow<'_>) -> TilesKey {
        TilesKey {
            tiles: now.tiles.to_vec(),
            hidden: now.hidden.to_vec(),
            failed: now.failed,
            view: (now.view.shadows, now.view.fade, now.view.night),
        }
    }

    /// Whether tiles made of `now` are the kept ones.
    fn same(&self, now: TilesNow<'_>) -> bool {
        self.view == (now.view.shadows, now.view.fade, now.view.night)
            && self.failed == now.failed
            && self.hidden == now.hidden
            && self.tiles == now.tiles
    }
}

/// An object's models and their bounds (as it stands: at the start of
/// the animation it is shown in, its rest pose without one; the object's
/// own space).
#[derive(Debug)]
struct Shown {
    composed: Composed,
    bounds: (Vec3, Vec3),
    /// How it stands in the area (its pause, at its start): what its box
    /// is around, and what a click is tried against.
    stance: mg_preview::compose::Stance,
}

/// How many of the scene's updates a look that no object has any more is
/// kept for (the blueprint about to be placed, the color a picker was at
/// a moment ago), before its models are let go.
const LOOKS_KEPT: u64 = 8;

/// A look made once: what is drawn (`None`: nothing could be), and the
/// models it names that could not be loaded.
#[derive(Debug)]
struct Kept<T> {
    look: Option<Arc<T>>,
    missing: Arc<Vec<String>>,
    /// The update it was last asked for in.
    used: u64,
}

/// The looks of an area's objects (their GPU models), by what they are
/// made from, so that objects that look the same share theirs. A look is
/// kept while an object holds it (its `Arc`, or that of its missing
/// models) and for [`LOOKS_KEPT`] updates after: every color a picker
/// passed over a placeable, every appearance tried in a creature's
/// Properties and every blueprint hovered was one more, kept until the
/// area's tab closed.
#[derive(Debug)]
struct Looks<T> {
    kept: HashMap<String, Kept<T>>,
    /// How many updates there were ([`Looks::sweep`]).
    clock: u64,
}

impl<T> Default for Looks<T> {
    fn default() -> Self {
        Looks { kept: HashMap::new(), clock: 0 }
    }
}

/// A look as its object holds it: what is drawn and what is missing.
type Held<T> = (Option<Arc<T>>, Arc<Vec<String>>);

impl<T> Looks<T> {
    /// The look of `key`, made by `make` (the look and its missing
    /// models) if it is not kept.
    fn get(&mut self, key: String, make: impl FnOnce() -> (Option<T>, Vec<String>)) -> Held<T> {
        let clock = self.clock;
        let kept = self.kept.entry(key).or_insert_with(|| {
            let (look, missing) = make();
            Kept { look: look.map(Arc::new), missing: Arc::new(missing), used: clock }
        });
        kept.used = clock;
        (kept.look.clone(), kept.missing.clone())
    }

    /// One update on: the looks no object holds and none asked for of
    /// late are let go. Where they were (their addresses), for what is
    /// kept by them.
    fn sweep(&mut self) -> Vec<usize> {
        self.clock += 1;
        let clock = self.clock;
        let mut gone = Vec::new();
        self.kept.retain(|_, k| {
            let held = Arc::strong_count(&k.missing) > 1
                || k.look.as_ref().is_some_and(|l| Arc::strong_count(l) > 1);
            let keep = held || clock - k.used <= LOOKS_KEPT;
            if !keep {
                gone.extend(k.look.as_ref().map(|l| Arc::as_ptr(l) as usize));
            }
            keep
        });
        gone
    }
}

fn emitted_chunks(model: &Model) -> impl Iterator<Item = &str> {
    model.nodes.iter().filter_map(|n| match &n.kind {
        mg_mdl::NodeKind::Emitter(e) => e.chunk.as_deref(),
        _ => None,
    })
}

/// The chunk models (`chunkname`) the emitters of `of` name, lower case.
fn chunk_names<'a>(
    of: impl Iterator<Item = &'a Arc<GpuModel>>,
) -> std::collections::HashSet<String> {
    of.flat_map(|gm| emitted_chunks(&gm.model)).map(str::to_ascii_lowercase).collect()
}

/// The models an area names that could not be loaded, each once, in
/// order: its tiles' (each tile's model and whether it is loaded) and
/// its objects' (what each one's look is missing). Of what the area has
/// now: a model no tile or object names any more is not among them.
fn missing_models<'a>(
    tiles: impl Iterator<Item = (Option<&'a String>, bool)>,
    objects: &[Option<Arc<Vec<String>>>],
) -> Vec<String> {
    let tiles = tiles.filter(|(_, loaded)| !loaded).filter_map(|(model, _)| model.cloned());
    let objects = objects.iter().flatten().flat_map(|m| m.iter().cloned());
    let mut missing: Vec<String> = tiles.chain(objects).collect();
    missing.sort();
    missing.dedup();
    missing
}

/// Which tiles are `hidden` (by index), of `tiles`: looked up once a tile,
/// not the list gone through for each (a brush's preview over a 32 by 32
/// area hides a thousand of a thousand). Empty where none is.
fn hidden_tiles(tiles: usize, hidden: &[usize]) -> Vec<bool> {
    let mut mask = vec![false; if hidden.is_empty() { 0 } else { tiles }];
    for &i in hidden {
        if let Some(slot) = mask.get_mut(i) {
            *slot = true;
        }
    }
    mask
}

/// A tile's model `name`, read by `models`, given its animations and put
/// on the GPU. (A model that is read and then breaks what builds it is left
/// out, as a missing one is: the toolset carries on.) `None`: it broke;
/// `Some(None)`: not found, or not readable.
fn build_tile(gpu: &Gpu, models: &Models<'_>, name: &str) -> Option<Option<Loaded>> {
    let load = |name: &str| models.load(name);
    mg_render::guard::guarded(name, || {
        let model = load(name)?;
        let anims = anim::animations_scaled(&model, &load);
        Some(Loaded::new(name, Arc::new(GpuModel::new(gpu, model)), anims))
    })
}

/// The tiles of `area` that grow grass (`grass`, by tile), where they
/// stand and their grass's sphere, as [`crate::grass_chosen`] takes them.
fn grown(area: &AreaModel, grass: &[Option<Arc<TileGrass>>]) -> Vec<Grown> {
    (area.tiles.iter().zip(grass).enumerate())
        .filter_map(|(i, (t, g))| {
            let g = g.as_ref()?;
            Some((i, t.position, t.transform().transform_point3(g.centre), g.radius))
        })
        .collect()
}

/// The most objects a list is taken to have, for [`object_place`].
const OBJECT_PLACES: usize = 1 << 24;

/// A placed object as its particles are kept by: its kind and its place
/// in its own list. (Not its place in the area's objects, every kind in
/// a row: a creature placed moved every placeable's, and each candle of a
/// tavern started its flame again.)
fn object_place(o: &AreaObject) -> usize {
    o.kind.index() * OBJECT_PLACES + o.index.min(OBJECT_PLACES - 1)
}

/// Gives `key` (an object's place and its model) the particles kept for
/// the same model at another place of the same kind's list that nothing
/// shown now is at (`wanted`: the keys of what is): an object before it
/// in its list was deleted or placed, and its particles go on rather
/// than start again.
/// The key of the particles of `source` (an [`mg_preview::compose::Emitting`]'s:
/// 0 the base, then its parts) of the object at `place` shown as `shown`
/// in [`AreaScene::particles`]' simulations: its place, a part's put
/// above every object's ([`carry_over`] takes one's particles only to
/// another place of the same kind and source), and its shown models'
/// address.
fn source_key(place: usize, shown: &Arc<Shown>, source: usize) -> SimKey {
    SimKey::placed((place + (source << SOURCE_SHIFT), Arc::as_ptr(shown) as usize))
}

/// What a particle simulation of [`AreaScene::particles`] is kept by from
/// one frame to the next: a tile's emitter, or an object's model that
/// emits. An object with a key of its caller's ([`AreaObject::key`]) has
/// its own by that key, the model's number among its models and the
/// model: they stay with it as its place among the area's objects moves,
/// and its base's across a re-dress that keeps the base's model. The
/// others are kept by their place in their own list
/// ([`AreaScene::particles`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SimKey {
    object: Option<ObjectKey>,
    /// A visual effect's ([`AreaScene::apply_effect`]): on `object`, or at
    /// a location where that is `None`.
    effect: Option<EffectKey>,
    /// One application, even if the effect key and model are reused
    /// before a draw. Its remaining particles keep this after it ends.
    serial: Option<u64>,
    at: (usize, usize),
}

impl SimKey {
    const fn placed(at: (usize, usize)) -> SimKey {
        SimKey { object: None, effect: None, serial: None, at }
    }

    /// Of keyed object `object`'s model `model` (its address), its
    /// `source`th that emits.
    fn keyed(object: ObjectKey, source: usize, model: &mg_mdl::Model) -> SimKey {
        let at = (source, std::ptr::from_ref(model) as usize);
        SimKey { object: Some(object), effect: None, serial: None, at }
    }

    /// Of effect `effect` on `object` (`None`: at a location), its
    /// `n`th model's `source`th that emits, `model`.
    fn of_effect(
        object: Option<ObjectKey>,
        effect: EffectKey,
        serial: u64,
        n: usize,
        source: usize,
        model: &mg_mdl::Model,
    ) -> SimKey {
        let at = ((n << 16) + source, std::ptr::from_ref(model) as usize);
        SimKey { object, effect: Some(effect), serial: Some(serial), at }
    }

    /// Of a gone effect model's particles living out (leftover `serial`),
    /// its `source`th that emits, `model`: the effect's key for it
    /// ([`SimKey::of_effect`]) less the effect.
    fn of_leftover(serial: u64, n: usize, source: usize, model: &mg_mdl::Model) -> SimKey {
        let at = ((n << 16) + source, std::ptr::from_ref(model) as usize);
        SimKey { object: None, effect: None, serial: Some(serial), at }
    }

    /// The seed of its simulation's random numbers: each its own.
    fn seed(&self) -> u64 {
        let of = |k: u64| k.wrapping_mul(0x9e37_79b9_7f4a_7c15);
        let object = self.object.map_or(0, |k| of(k.0));
        let effect = self.effect.map_or(0, |k| of(k.0 ^ 0x5bd1_e995).rotate_left(17));
        object ^ effect ^ self.at.0 as u64
    }
}

/// Where [`source_key`] puts a part's number: above every object's
/// place ([`OBJECT_PLACES`] a kind), below the tiles' keys (counted down
/// from the top and the middle).
const SOURCE_SHIFT: u32 = 40;

fn carry_over<T>(
    sims: &mut HashMap<SimKey, T>,
    key: SimKey,
    wanted: &std::collections::HashSet<SimKey>,
) {
    // (A keyed object's keep their key.)
    if key.object.is_some() || sims.contains_key(&key) {
        return;
    }
    let kind = |place: usize| place / OBJECT_PLACES;
    let (key_place, key_look) = key.at;
    let from = (sims.keys())
        .filter(|k| k.object.is_none() && k.serial.is_none())
        .filter(|k| k.at.1 == key_look && kind(k.at.0) == kind(key_place) && !wanted.contains(k))
        // (The nearest place: the one it most likely was.)
        .min_by_key(|k| k.at.0.abs_diff(key_place))
        .copied();
    if let Some(sim) = from.and_then(|k| sims.remove(&k)) {
        sims.insert(key, sim);
    }
}

/// What an area's loaded models use.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Usage {
    pub tile_models: usize,
    pub object_models: usize,
    pub meshes: usize,
    pub triangles: usize,
    pub buffer_bytes: u64,
    pub textures: usize,
    /// The objects posed anew by the last step ([`AreaScene::step`]) and
    /// by the last scene drawn: not those holding still as they were
    /// (paused, held at a one-shot's end, a static placeable), drawn as a
    /// step posed them, or out of sight ([`View::sight`]).
    pub posed: usize,
}

/// What the last scene and the last particles made went through, for a
/// test to count ([`AreaScene::counts`]): plain sums, kept as they go.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SceneCounts {
    /// The area's tiles, those drawn (not hidden, not failed), and of
    /// those the ones playing an animation (posed anew each scene).
    pub tiles: usize,
    pub tiles_drawn: usize,
    pub tiles_animated: usize,
    /// The tiles posed anew in the last scene (not kept still): those
    /// playing an animation, and those with a source light's flame
    /// burning on them.
    pub tiles_moving: usize,
    /// The tiles' instances made in the last scene (not copied from those
    /// kept: a tile that moves, or every tile where they were made anew),
    /// and whether they were all made anew (1) or kept (0).
    pub instances_rebuilt: usize,
    pub tiles_remade: usize,
    /// The particles: the tiles' nodes looked at for an emitter, the
    /// steps of the walk for the tiles' source flames (a tile, or a slot
    /// of one).
    pub scan_nodes: usize,
    pub flame_steps: usize,
    /// Animation nodes copied for the tiles' emitters, and their bytes.
    /// Both are zero since tile layers started borrowing tracks.
    pub keys_cloned: usize,
    pub key_bytes: usize,
    /// Live particles, excluding copies kept for chunk motion after a restart.
    pub particles: usize,
    /// Historical work estimate in groups of four vertices per batch.
    /// Each drawn particle quad uses six vertices.
    pub quads: usize,
}

/// An area's models, loaded. Models are kept by name (tiles) and by
/// preview (objects), so that updating the scene after an edit loads only
/// what is new.
#[derive(Debug, Default)]
pub struct AreaScene {
    /// How many times it was settled ([`AreaScene::settled`]).
    settled: u64,
    /// By tile index.
    tiles: Vec<Option<Arc<Loaded>>>,
    /// The tile border's models, as [`AreaModel::border`] lists them.
    border: Vec<Option<Arc<Loaded>>>,
    /// By object (as in [`AreaModel::objects`]).
    objects: Vec<Option<Arc<Shown>>>,
    /// By object, the models its look names that could not be loaded.
    object_missing: Vec<Option<Arc<Vec<String>>>>,
    tile_cache: HashMap<String, Option<Arc<Loaded>>>,
    object_cache: Looks<Shown>,
    /// The models read so far, by name (`None`: not there, or not
    /// readable), while something drawn is made of them: a new look's
    /// models and their supermodels (a creature's animations) are not
    /// read from the resources again for each look.
    parsed: HashMap<String, Option<Arc<Model>>>,
    flame: Option<Option<Loaded>>,
    /// The models chunk emitters throw (`chunkName`), by name, lower
    /// case (`None`: not there, or not readable): those of the emitters
    /// of the tiles' and objects' models, loaded as they are.
    chunk_models: HashMap<String, Option<Arc<GpuModel>>>,
    /// The skybox's day and night models, and its skyboxes.2da row.
    sky: [Option<Arc<GpuModel>>; 2],
    sky_box: Option<u32>,
    /// The game's `skyfade1`, with a sky.
    sky_fade: Option<Arc<GpuModel>>,
    /// lightcolor.2da colours by row.
    colors: Vec<Vec3>,
    /// Models named by the area's tiles or its objects' previews that
    /// could not be loaded: of what it has now (`missing_models`).
    pub missing: Vec<String>,
    /// Of those, the tiles' models that were read and then broke what
    /// builds them (a panic, caught): a renderer that fails every model
    /// fails them all, and they are what the area view's watch expects
    /// drawn all the same ([`AreaScene::failed_tiles`]).
    broken: std::collections::HashSet<String>,
    /// The loaded tiles and objects that failed while posed (by where they
    /// are kept): left out from then on.
    failed: RefCell<std::collections::HashSet<usize>>,
    /// Moonglow's arrow ([`crate::marker`]).
    arrow: Option<Arc<GpuModel>>,
    /// Stores as the game's marker for one (a $) rather than as arrows.
    pub merchant_signs: bool,
    /// By tile index, the grass it grows ([`crate::grass::tufts`]).
    tile_grass: Vec<Option<Arc<TileGrass>>>,
    /// Precomputed per-tile grown grass descriptors and generation bumped when rebuilt.
    grown_tiles: Vec<Grown>,
    grass_gen: u64,
    grass_sight_cache: RefCell<Option<(u64, Sight, Vec<GrassDraw>)>>,
    /// The objects the last step and the last scene posed anew
    /// ([`Usage::posed`]).
    posed: std::cell::Cell<(usize, usize)>,
    /// What the last scene and particles went through ([`SceneCounts`]).
    counts: std::cell::Cell<SceneCounts>,
    /// The tiles' part of the last scene ([`KeptTiles`]).
    kept_tiles: RefCell<KeptTiles>,
    /// The tiles with emitters and flames ([`KeptEmitters`]).
    kept_emitters: RefCell<KeptEmitters>,
    /// Visual effects' models, by name, while an effect in some
    /// [`Live`] has them ([`AreaScene::apply_effect`]).
    effect_cache: HashMap<String, std::sync::Weak<Composed>>,
    /// What grows (by material) that the grass was made for, and the
    /// grass of each tile model, by name.
    grass_for: Vec<(u32, GrassLook)>,
    grass_cache: HashMap<(String, u32), Option<Arc<TileGrass>>>,
    /// The grass of chunks far off, each in one mesh, by chunk
    /// ([`crate::grass_view`]).
    chunk_grass: HashMap<(i32, i32), ChunkGrass>,
    /// What puts them together.
    chunk_worker: Option<crate::grass_view::ChunkWorker>,
    /// The tile models' walkmeshes, by name.
    walkmesh_cache: HashMap<String, Option<Arc<Walkmesh>>>,
}

/// Loads models (and their supermodels) by name, each once.
struct Models<'a> {
    game: &'a GameData,
    cache: RefCell<HashMap<String, Option<Arc<Model>>>>,
}

impl Models<'_> {
    fn load(&self, name: &str) -> Option<Arc<Model>> {
        let name = name.to_ascii_lowercase();
        if let Some(m) = self.cache.borrow().get(&name) {
            return m.clone();
        }
        let m = self
            .game
            .resman
            .get_named(&name, ResType::MDL)
            .ok()
            .and_then(|d| Model::read(&d).ok())
            .map(Arc::new);
        self.cache.borrow_mut().insert(name, m.clone());
        m
    }
}

impl AreaScene {
    /// Loads the models of `area`'s tiles and objects.
    pub fn new(gpu: &Gpu, game: &GameData, area: &AreaModel) -> AreaScene {
        let mut scene = AreaScene { colors: light_colors(game), ..Default::default() };
        scene.update(gpu, game, area);
        let models = scene.models(game);
        scene.load_sky(gpu, &models, game, area);
        scene.keep(models);
        scene
    }

    /// What loads models for this scene, with those it has read so far
    /// (taken out of the scene while it is at work: [`AreaScene::keep`]
    /// puts them back).
    fn models<'a>(&mut self, game: &'a GameData) -> Models<'a> {
        Models { game, cache: RefCell::new(std::mem::take(&mut self.parsed)) }
    }

    /// Puts back the models read ([`AreaScene::models`]).
    fn keep(&mut self, models: Models<'_>) {
        self.parsed = models.cache.into_inner();
    }

    /// After an update: lets go of the looks no object has any more
    /// ([`Looks::sweep`]) with what was noted of them, and of the models
    /// read that nothing drawn is made of; and says what is missing of
    /// what `area` has now.
    fn settle(&mut self, area: &AreaModel) {
        self.settled += 1;
        let gone = self.object_cache.sweep();
        self.settle_tiles(area, gone);
    }

    /// [`AreaScene::settle`]'s tiles' half (the looks of objects left as
    /// they are; `gone`: where the looks let go were): lets go of the
    /// tiles' models, walkmeshes, grass and chunk models nothing of `area`
    /// has any more, and says what is missing.
    fn settle_tiles(&mut self, area: &AreaModel, mut gone: Vec<usize>) {
        let active_tiles: std::collections::HashSet<&str> =
            area.tiles.iter().filter_map(|t| t.model.as_deref()).collect();
        let loaded_tiles: std::collections::HashSet<&str> = active_tiles
            .iter()
            .copied()
            .chain(area.border.iter().map(|b| b.model.as_str()))
            .collect();
        self.tile_cache.retain(|name, loaded| {
            let keep = loaded_tiles.contains(name.as_str());
            if !keep && let Some(l) = loaded {
                gone.push(Arc::as_ptr(l) as usize);
            }
            keep
        });
        if !gone.is_empty() {
            self.failed.borrow_mut().retain(|ptr| !gone.contains(ptr));
        }
        self.broken.retain(|name| active_tiles.contains(name.as_str()));
        self.walkmesh_cache.retain(|name, _| active_tiles.contains(name.as_str()));
        self.grass_cache.retain(|(name, _), _| active_tiles.contains(name.as_str()));
        let active_chunks: std::collections::HashSet<(i32, i32)> =
            area.tiles.iter().map(|t| crate::grass_view::chunk_of(t.position)).collect();
        self.chunk_grass.retain(|k, _| active_chunks.contains(k));
        let active_chunk_models = chunk_names(self.active_gpu_models());
        self.chunk_models.retain(|k, _| active_chunk_models.contains(k));
        self.parsed.retain(|_, m| m.as_ref().is_none_or(|m| Arc::strong_count(m) > 1));
        let tiles =
            area.tiles.iter().zip(&self.tiles).map(|(t, l)| (t.model.as_ref(), l.is_some()));
        self.missing = missing_models(tiles, &self.object_missing);
    }

    /// Loads the skybox's day and night models (skyboxes.2da), unless it
    /// is the one loaded.
    fn load_sky(&mut self, gpu: &Gpu, models: &Models<'_>, game: &GameData, area: &AreaModel) {
        if self.sky_box == Some(area.lighting.sky_box) {
            return;
        }
        self.sky_box = Some(area.lighting.sky_box);
        self.sky = [false, true].map(|night| {
            area.lighting
                .sky_model(game, night)
                .and_then(|m| models.load(&m))
                .map(|m| Arc::new(GpuModel::new(gpu, m)))
        });
        if self.sky_fade.is_none() && self.sky.iter().any(Option::is_some) {
            self.sky_fade = models.load("skyfade1").map(|m| Arc::new(GpuModel::new(gpu, m)));
        }
    }

    /// Whether `object` (its models `shown`, if any) is drawn as the
    /// arrow: a waypoint or store without a marker model, and stores
    /// unless their signs are asked for.
    fn as_arrow(&self, object: &AreaObject, shown: Option<&Arc<Shown>>) -> bool {
        object.kind.has_arrow()
            && self.arrow.is_some()
            && (shown.is_none() || (object.kind == ObjectKind::Store && !self.merchant_signs))
    }

    /// The arrow standing for an object at `transform`.
    fn arrow_instance(&self, transform: Mat4) -> Option<Instance> {
        let arrow = self.arrow.clone()?;
        Some(Instance { unlit: true, ..Instance::new(arrow, transform) })
    }

    /// Whether object `i` has something in the scene (its models, a marker
    /// model or the arrow), rather than a marker drawn over the view.
    pub fn draws(&self, area: &AreaModel, i: usize) -> bool {
        match (area.objects.get(i), self.objects.get(i)) {
            (Some(o), Some(shown)) => shown.is_some() || self.as_arrow(o, shown.as_ref()),
            _ => false,
        }
    }

    /// Follows `area` after an edit: loads the models of tiles and objects
    /// not seen before.
    pub fn update(&mut self, gpu: &Gpu, game: &GameData, area: &AreaModel) {
        let models = self.models(game);
        if self.arrow.is_none() {
            self.arrow = Some(Arc::new(GpuModel::new(gpu, Arc::new(crate::marker::arrow()))));
        }
        // A skybox chosen anew (Area Properties).
        if self.sky_box.is_some() {
            self.load_sky(gpu, &models, game, area);
        }
        self.update_with(gpu, area, &models);
        self.keep(models);
        self.settle(area);
        self.update_grass(gpu, game, area, &area.grass);
    }

    /// [`AreaScene::update`]'s tiles and objects, their models read by
    /// `models`.
    fn update_with(&mut self, gpu: &Gpu, area: &AreaModel, models: &Models<'_>) {
        // (As in [`AreaScene::update_tiles`]: the kept tiles' models let go.)
        *self.kept_tiles.get_mut() = KeptTiles::default();
        *self.kept_emitters.get_mut() = KeptEmitters::default();
        // (The area's meshes lie together in the meshes' chunks, in the
        // order its tiles and objects are met: the game's solid draws of a
        // material, in that order, then bind few chunks. A chunk made for
        // them is of about their size: that of the models not built yet.)
        let _together = gpu.meshes_together(self.unbuilt_extent(area, models));
        let load = |name: &str| models.load(name);
        self.tiles = (area.tiles.iter())
            .map(|t| self.tile_model(gpu, models, t.model.as_deref()?))
            .collect();
        self.load_border(gpu, area, models);
        // Objects that look the same share their models.
        let object_cache = &mut self.object_cache;
        (self.objects, self.object_missing) = area
            .objects
            .iter()
            .map(|o| shown(gpu, object_cache, o.preview.as_ref(), &load))
            .unzip();
        let needs_flame = area.tiles.iter().any(|t| t.source_lights.iter().any(|&s| s > 0));
        if needs_flame && self.flame.is_none() {
            self.flame = Some(build_tile(gpu, models, "fx_flame01").flatten());
        }
        self.load_chunks(gpu, models);
    }

    /// About how many vertices and indices the rigid meshes of `area`'s
    /// tiles, tile border and objects' base models have, of those the
    /// scene has not built ([`mg_render::rigid_extent`]): each model
    /// counted once (models are read once, [`Models`]).
    fn unbuilt_extent(&self, area: &AreaModel, models: &Models<'_>) -> (u64, u64) {
        let mut extent = (0, 0);
        let mut add = |name: &str| {
            if let Some(model) = models.load(name) {
                let (v, i) = mg_render::rigid_extent(&model);
                extent = (extent.0 + v, extent.1 + i);
            }
        };
        let tiles: std::collections::HashSet<String> =
            (area.tiles.iter().filter_map(|t| t.model.as_deref()))
                .chain(area.border.iter().map(|b| b.model.as_str()))
                .filter(|name| !self.tile_cache.contains_key(*name))
                .map(str::to_ascii_lowercase)
                .collect();
        tiles.iter().for_each(|name| add(name));
        // (Each look of the objects its base model's, a look its own
        // meshes (a tinted one's are copies); only while the scene has
        // none built: after an edit few are new, and their keys are dear
        // to make.)
        if self.object_cache.kept.is_empty() {
            let looks: HashMap<String, &str> = (area.objects.iter())
                .filter_map(|o| o.preview.as_ref())
                .map(|p| (format!("{p:?}"), p.base.model.as_str()))
                .collect();
            looks.values().for_each(|name| add(name));
        }
        extent
    }

    /// A tile's model `name` as it is drawn: built (read, given its
    /// animations, put on the GPU) unless the scene has it already. `None`
    /// where it is not found, not readable or broke what builds it (noted
    /// in [`AreaScene::broken`]).
    fn tile_model(&mut self, gpu: &Gpu, models: &Models<'_>, name: &str) -> Option<Arc<Loaded>> {
        if let Some(loaded) = self.tile_cache.get(name) {
            return loaded.clone();
        }
        let built = build_tile(gpu, models, name);
        if built.is_none() {
            self.broken.insert(name.to_owned());
        }
        let loaded = built.flatten().map(Arc::new);
        self.tile_cache.insert(name.to_owned(), loaded.clone());
        loaded
    }

    /// The tile border's models ([`AreaModel::border`]), each built once.
    /// (A model not found or broken is left out, and not counted among the
    /// area's missing ones: the area names none.)
    fn load_border(&mut self, gpu: &Gpu, area: &AreaModel, models: &Models<'_>) {
        let tile_cache = &mut self.tile_cache;
        self.border = (area.border.iter())
            .map(|b| {
                tile_cache
                    .entry(b.model.clone())
                    .or_insert_with(|| build_tile(gpu, models, &b.model).flatten().map(Arc::new))
                    .clone()
            })
            .collect();
    }

    /// Follows `area` after the tiles at `at` (their indexes) were set
    /// anew, as a server's `SetTile` sets them (another tile of the
    /// tileset, turned or raised: [`AreaModel::set_tiles`] sets them and
    /// says which changed). Only those tiles are shown anew:
    ///
    /// - **models**: a model no tile had is read and built; one another
    ///   tile (or the tile border) has is shared, with nothing read. The
    ///   other tiles keep theirs, and the scene keeps what it has loaded
    ///   (objects' looks, the sky, chunk models, read models); a model no
    ///   tile has any more is let go.
    /// - **grass**: those tiles' grown again, for what grows now
    ///   ([`AreaScene::grass_grown`]); a far chunk of grass with one of them
    ///   in it is put together again when it is next seen
    ///   ([`AreaScene::grow_grass`]).
    /// - **the tile border**, which follows the edge tiles' heights, and
    ///   the source lights' flame, if a tile now has one.
    /// - **lights**: nothing to load. A tile's lights (its main and source
    ///   lights, its lights' nodes) and the scene's list of lights are made
    ///   with each scene ([`AreaScene::scene`]) from the tile as it is now.
    ///
    /// The scene is then as [`AreaScene::new`] makes it of `area`. The
    /// ground's walkmeshes, for height and picking, are the
    /// [`crate::walk::Ground`]'s: [`crate::walk::Ground::update_tiles`]
    /// follows the same tiles. An area of another size than the one shown,
    /// and a change beyond its tiles (lighting, the sky, objects), are
    /// [`AreaScene::update`]'s.
    ///
    /// ```no_run
    /// # fn f(gpu: &mg_render::Gpu, game: &mg_rules::GameData, set: &mg_set::Tileset,
    /// #      area: &mut mg_area::AreaModel, scene: &mut mg_area::AreaScene,
    /// #      ground: &mut mg_area::walk::Ground) {
    /// use mg_area::values::Tile;
    /// // A server set tile 216 to the tileset's tile 12, a quarter turn, one step up.
    /// let set_tile = Tile { orientation: 1, height: 1, ..Tile::new(12) };
    /// let changed = area.set_tiles(game, Some(set), &[(216, set_tile)]);
    /// scene.update_tiles(gpu, game, area, &changed);
    /// ground.update_tiles(game, area, &changed);
    /// # }
    /// ```
    pub fn update_tiles(&mut self, gpu: &Gpu, game: &GameData, area: &AreaModel, at: &[usize]) {
        // (The kept tiles and emitters hold their models: let go of, so
        // that a model no tile has now is let go of as well.)
        *self.kept_tiles.get_mut() = KeptTiles::default();
        *self.kept_emitters.get_mut() = KeptEmitters::default();
        let count = area.tiles.len();
        if self.tiles.len() != count || self.tile_grass.len() != count {
            self.update(gpu, game, area);
            return;
        }
        let at: Vec<usize> = at.iter().copied().filter(|&i| i < count).collect();
        let models = self.models(game);
        for &i in &at {
            self.tiles[i] = (area.tiles[i].model.as_deref())
                .and_then(|name| self.tile_model(gpu, &models, name));
        }
        self.load_border(gpu, area, &models);
        let flames = at.iter().any(|&i| area.tiles[i].source_lights.iter().any(|&s| s > 0));
        if flames && self.flame.is_none() {
            self.flame = Some(build_tile(gpu, &models, "fx_flame01").flatten());
        }
        // (The chunk models the emitters of these tiles, the border and the
        // flame throw; the other tiles' are loaded.)
        let tiles = (at.iter().filter_map(|&i| self.tiles[i].as_ref()))
            .chain(self.border.iter().flatten())
            .map(|l| &l.gpu);
        let names = self.chunks_of(tiles.chain(self.flame.iter().flatten().map(|l| &l.gpu)));
        self.load_chunk_models(gpu, &models, names);
        self.keep(models);
        let growing = self.grass_for.clone();
        let changed = self.grow_tiles(gpu, game, at.iter().map(|&i| &area.tiles[i]), &growing);
        for (&i, grass) in at.iter().zip(changed) {
            self.tile_grass[i] = grass;
        }
        self.grown_tiles = grown(area, &self.tile_grass);
        self.grass_gen = self.grass_gen.wrapping_add(1);
        *self.grass_sight_cache.borrow_mut() = None;
        self.settle_tiles(area, Vec::new());
    }

    /// Loads the models the chunk emitters of the tiles' and objects'
    /// models throw, those not loaded yet. (Most models have none: a
    /// look at each one's emitters.)
    fn active_gpu_models(&self) -> impl Iterator<Item = &Arc<GpuModel>> {
        let tiles = self.tiles.iter().chain(&self.border).flatten().map(|l| &l.gpu);
        let flame = self.flame.iter().flatten().map(|l| &l.gpu);
        let emitting = self.objects.iter().flatten().filter(|s| s.composed.emits());
        let objects = emitting.flat_map(|s| s.composed.models());
        tiles.chain(flame).chain(objects)
    }

    fn load_chunks(&mut self, gpu: &Gpu, models: &Models<'_>) {
        let names: Vec<String> = chunk_names(self.active_gpu_models())
            .into_iter()
            .filter(|c| !self.chunk_models.contains_key(c))
            .collect();
        self.load_chunk_models(gpu, models, names);
    }

    /// [`AreaScene::load_chunks`] of the objects at `at` alone (the tiles'
    /// and the others' loaded already).
    fn load_object_chunks(&mut self, gpu: &Gpu, models: &Models<'_>, at: &[usize]) {
        let shown = at.iter().filter_map(|&i| self.objects.get(i)?.as_ref());
        let emitting = shown.filter(|s| s.composed.emits());
        let names = self.chunks_of(emitting.flat_map(|s| s.composed.models()));
        self.load_chunk_models(gpu, models, names);
    }

    fn chunks_of<'a>(&self, of: impl Iterator<Item = &'a Arc<GpuModel>>) -> Vec<String> {
        chunk_names(of).into_iter().filter(|c| !self.chunk_models.contains_key(c)).collect()
    }

    /// Loads the chunk models `names`.
    fn load_chunk_models(&mut self, gpu: &Gpu, models: &Models<'_>, names: Vec<String>) {
        for name in names {
            let built = models
                .load(&name)
                .and_then(|m| mg_render::guard::guarded(&name, || Arc::new(GpuModel::new(gpu, m))));
            self.chunk_models.insert(name, built);
        }
    }

    /// The objects at `at` (their places in `area.objects`) shown anew,
    /// and those `area` has past the ones shown (put at the end of its
    /// objects), the rest as they were: after an edit of those alone
    /// ([`crate::AreaModel::read_objects`]), a look changed or objects
    /// added. [`AreaScene::update`] shows every object and tile anew.
    ///
    /// For a game client, whose objects come, move, change and go every
    /// frame (`crates/mg-area/examples/client_objects.rs` shows it):
    ///
    /// - **moved**: nothing to do here. The scene ([`AreaScene::scene`])
    ///   draws each object where [`crate::AreaObject::model_transform`]
    ///   puts it as it is made; [`crate::AreaObject::move_to`] moves one.
    /// - **its look changed** (its `preview`): its place in `at`. A look
    ///   seen before (by any object, or by this one within the last few
    ///   updates) is shown again from what was loaded; a new one loads its
    ///   models, each read once while anything shows it.
    /// - **added**: pushed onto `area.objects` (with
    ///   [`crate::AreaObject::from_values`]), then this, `at` empty or not.
    /// - **taken out**: `area.objects.remove(i)`, then
    ///   [`AreaScene::remove_object`]`(area, i)`. The scene pairs each
    ///   object with what it shows by place: one taken out of `area` alone
    ///   would have the objects after it drawn with their neighbors' looks
    ///   until the next update of the objects, which, finding fewer
    ///   objects than it shows, shows them all anew; and for good, were
    ///   another pushed before it (as many objects again: nothing tells).
    ///   So each one taken out is told here before any is added.
    ///
    /// Objects added are taken to be at the end: the area's model read
    /// whole again (its objects in the GIT's order, by kind) is shown with
    /// [`AreaScene::update`].
    ///
    /// None of these loads a model already loaded, or builds a tile again.
    /// An object's `index` (its place among those of its kind) keys its
    /// particles from one scene to the next: a client gives each object of
    /// a kind its own, under 2^24.
    pub fn update_objects(&mut self, gpu: &Gpu, game: &GameData, area: &AreaModel, at: &[usize]) {
        self.update_previews(gpu, game, area, at, |_| None);
    }

    /// As [`Self::update_objects`], with a private look for each changed
    /// object that needs one. Returning `None` restores its ordinary look.
    /// The area and the previews shared by other views stay untouched.
    pub fn update_previews(
        &mut self,
        gpu: &Gpu,
        game: &GameData,
        area: &AreaModel,
        at: &[usize],
        preview: impl Fn(usize) -> Option<mg_preview::Preview>,
    ) {
        let had = self.objects.len();
        if area.objects.len() < had || self.object_missing.len() != had {
            self.update(gpu, game, area);
            return;
        }
        self.objects.resize(area.objects.len(), None);
        self.object_missing.resize(area.objects.len(), None);
        let models = self.models(game);
        let load = |name: &str| models.load(name);
        let fresh: Vec<usize> =
            (at.iter().copied()).filter(|&i| i < had).chain(had..area.objects.len()).collect();
        for &i in &fresh {
            let look = preview(i);
            let look = look.as_ref().or(area.objects[i].preview.as_ref());
            (self.objects[i], self.object_missing[i]) =
                shown(gpu, &mut self.object_cache, look, &load);
        }
        self.load_object_chunks(gpu, &models, &fresh);
        self.keep(models);
        self.settle(area);
    }

    /// Takes out what is shown of object `i`, after it was taken out of
    /// `area` (`area.objects.remove(i)`): the objects after it keep what
    /// they show, one place on, and the models no object shows any more
    /// are let go after a few updates. Nothing is loaded or read.
    pub fn remove_object(&mut self, area: &AreaModel, i: usize) {
        self.remove_objects(area, &[i]);
    }

    /// [`AreaScene::remove_object`] for several objects at once, after
    /// they were taken out of `area`: `places` are where they were
    /// before any was taken out (in any order; one given twice, or past
    /// the end, is taken out once or not at all). The scene is settled
    /// once (the looks and tiles nothing shows let go of in one sweep), not
    /// once for each: a game client's crowd leaving the view in one update.
    pub fn remove_objects(&mut self, area: &AreaModel, places: &[usize]) {
        let mut places = places.to_vec();
        places.sort_unstable();
        places.dedup();
        for &i in places.iter().rev() {
            if i < self.objects.len() && i < self.object_missing.len() {
                self.objects.remove(i);
                self.object_missing.remove(i);
            }
        }
        self.settle(area);
    }

    /// How many times the scene has been settled (what nothing shows let
    /// go of): for the tests, which hold a batch of changes to one.
    pub fn settled(&self) -> u64 {
        self.settled
    }

    /// Grows `growing` (what grows on each surface material: the area's
    /// own, [`AreaModel::grass`], or settings being tried out) on
    /// `area`'s tiles: each tile model's grass is made once, until what
    /// grows changes.
    pub fn update_grass(
        &mut self,
        gpu: &Gpu,
        game: &GameData,
        area: &AreaModel,
        growing: &[(u32, GrassLook)],
    ) {
        if self.grass_for != growing {
            self.grass_for = growing.to_vec();
            self.grass_cache.clear();
            self.chunk_grass.clear();
            if let Some(worker) = &mut self.chunk_worker {
                worker.reset();
            }
        }
        self.tile_grass = self.grow_tiles(gpu, game, area.tiles.iter(), growing);
        self.grown_tiles = grown(area, &self.tile_grass);
        self.grass_gen = self.grass_gen.wrapping_add(1);
        *self.grass_sight_cache.borrow_mut() = None;
    }

    /// Each model and variant grows once. Collect the distinct jobs in tile
    /// order, including the misses saved as None. The walkmeshes are read
    /// here, once per model, before any work goes to another thread.
    fn grow_tiles<'a>(
        &mut self,
        gpu: &Gpu,
        game: &GameData,
        tiles: impl Iterator<Item = &'a AreaTile>,
        growing: &[(u32, GrassLook)],
    ) -> Vec<Option<Arc<TileGrass>>> {
        if growing.is_empty() {
            return tiles.map(|_| None).collect();
        }
        let mut jobs = Vec::new();
        let keys: Vec<_> = tiles
            .map(|tile| {
                let name = tile.model.as_ref()?;
                let key = (name.clone(), crate::grass::variant(tile.column, tile.row));
                self.grass_cache.entry(key.clone()).or_insert_with(|| {
                    let walk = self
                        .walkmesh_cache
                        .entry(name.clone())
                        .or_insert_with(|| Walkmesh::of_tile(game, name).map(Arc::new));
                    if let Some(walk) = walk {
                        jobs.push((key.clone(), walk.clone(), None));
                    }
                    None
                });
                Some(key)
            })
            .collect();
        // A drag changes all the grass every frame. Up to three
        // threads help with a large batch, each growing a whole variant
        // from its own seed. The calling thread also works, taking all
        // the jobs if no helper could start. Draw order stays tile order.
        let hands = (jobs.len() / 4).min(4);
        let next = std::sync::Mutex::new(jobs.iter_mut());
        let grow = || loop {
            let job = next.lock().unwrap_or_else(|e| e.into_inner()).next();
            let Some(((name, variant), walk, result)) = job else {
                break;
            };
            *result = mg_render::guard::guarded("grass", || {
                let model = crate::grass::tufts(name, *variant, &walk.faces, growing)?;
                let densities = crate::grass::densities(&model, &walk.faces, growing);
                Some(Arc::new(TileGrass::new(gpu, model, densities)))
            })
            .flatten();
        };
        if hands < 2 {
            grow();
        } else {
            std::thread::scope(|scope| {
                let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
                for _ in 1..hands.min(threads) {
                    let _ = std::thread::Builder::new()
                        .name("tile grass".into())
                        .spawn_scoped(scope, grow);
                }
                grow();
            });
        }
        for (key, _, grass) in jobs {
            self.grass_cache.insert(key, grass);
        }
        keys.into_iter().map(|key| self.grass_cache[&key?].clone()).collect()
    }

    /// What grows that the grass shown was made for.
    pub fn grass_grown(&self) -> &[(u32, GrassLook)] {
        &self.grass_for
    }

    /// What `sight` sees of the grass of `area` ([`crate::grass_chosen`]),
    /// cached across frames while both the grown grass generation and
    /// `sight` remain unchanged.
    fn grass_in_sight(&self, area: &AreaModel, sight: &Sight) -> std::cell::Ref<'_, [GrassDraw]> {
        let current =
            self.grass_sight_cache.borrow().as_ref().is_some_and(|(generation, seen, _)| {
                *generation == self.grass_gen && *seen == *sight
            });
        if !current {
            let draws = if area.tiles.len() == self.tile_grass.len() {
                crate::grass_chosen(&self.grown_tiles, sight)
            } else {
                crate::grass_chosen(&grown(area, &self.tile_grass), sight)
            };
            self.grass_sight_cache.replace(Some((self.grass_gen, *sight, draws)));
        }
        // Both the worker and the scene read the list, including each
        // chunk's tile indices. Neither needs its own copy.
        std::cell::Ref::map(self.grass_sight_cache.borrow(), |cache| {
            cache.as_ref().expect("filled above").2.as_slice()
        })
    }

    /// What the grass of chunk `tiles` (by index) is made of now: each
    /// tile's index, its grass and where it stands.
    fn made_of<'a>(
        &'a self,
        area: &'a AreaModel,
        tiles: &'a [usize],
    ) -> impl ExactSizeIterator<Item = (usize, Option<&'a Arc<TileGrass>>, Mat4)> + 'a {
        tiles.iter().map(|&i| (i, self.tile_grass[i].as_ref(), area.tiles[i].transform()))
    }

    /// The chunk's grass in one mesh, if it is made and of what the chunk
    /// has now.
    fn chunk_made(
        &self,
        area: &AreaModel,
        key: (i32, i32),
        tiles: &[usize],
    ) -> Option<&ChunkGrass> {
        self.chunk_grass.get(&key).filter(|c| c.is_of(self.made_of(area, tiles)))
    }

    /// Has the grass of the chunks far off that `sight` sees put together,
    /// those not yet (or that have changed), nearest first, on a thread of
    /// its own, and takes those made since the last call: until they are,
    /// their tiles are drawn one by one (the same tufts). Whether some are
    /// being made.
    pub fn grow_grass(&mut self, gpu: &Gpu, area: &AreaModel, sight: &Sight) -> bool {
        if self.chunk_worker.is_none() {
            self.chunk_worker = crate::grass_view::ChunkWorker::start();
        }
        let Some(worker) = self.chunk_worker.as_mut() else { return false };
        self.chunk_grass.extend(worker.made());
        let mut wanted: Vec<(f32, (i32, i32), MadeOf)> = self
            .grass_in_sight(area, sight)
            .iter()
            .filter_map(|d| match d {
                GrassDraw::Chunk(key, tiles) if self.chunk_made(area, *key, tiles).is_none() => {
                    let at = area.tiles[tiles[0]].position;
                    let made_of = (self.made_of(area, tiles))
                        .filter_map(|(i, grass, transform)| Some((i, grass?.clone(), transform)))
                        .collect();
                    Some((at.distance(sight.eye), *key, made_of))
                }
                _ => None,
            })
            .collect();
        wanted.sort_by(|a, b| a.0.total_cmp(&b.0));
        let Some(worker) = self.chunk_worker.as_mut() else { return false };
        for (_, key, made_of) in wanted {
            worker.make(gpu, key, made_of);
        }
        worker.busy()
    }

    /// `object` (not in the area: a blueprint about to be placed) as
    /// see-through models, `opacity` opaque, and its box in its own space;
    /// no models and a marker's box for an object without models (a
    /// sound).
    pub fn ghost(
        &mut self,
        gpu: &Gpu,
        game: &GameData,
        object: &AreaObject,
        time: f32,
        opacity: f32,
    ) -> (Vec<Instance>, (Vec3, Vec3)) {
        let models = self.models(game);
        let (shown, _) =
            shown(gpu, &mut self.object_cache, object.preview.as_ref(), &|name| models.load(name));
        self.keep(models);
        if self.as_arrow(object, shown.as_ref()) {
            let arrow = self.arrow_instance(object.model_transform());
            let out = arrow.into_iter().map(|i| Instance { opacity, ..i }).collect();
            return (out, crate::marker::arrow_bounds());
        }
        let Some(shown) = shown else {
            return (Vec::new(), crate::pick::marker_bounds(object.kind));
        };
        let c = &shown.composed;
        let mut out = c.instances(c.idle.as_deref(), time, object.model_transform());
        for i in &mut out {
            i.opacity = opacity;
            i.unlit = object.kind.is_marker();
        }
        (out, shown.bounds)
    }

    /// `tiles` (not the area's: what a brush would make of them) as
    /// `view` shows them, `opacity` opaque, their models loaded (and kept)
    /// as the area's are.
    pub fn preview_tiles(
        &mut self,
        gpu: &Gpu,
        game: &GameData,
        tiles: &[AreaTile],
        view: &View,
        opacity: f32,
    ) -> Vec<Instance> {
        let models = self.models(game);
        let out = self.preview_tiles_with(gpu, &models, tiles, view, opacity);
        self.keep(models);
        out
    }

    fn preview_tiles_with(
        &mut self,
        gpu: &Gpu,
        models: &Models<'_>,
        tiles: &[AreaTile],
        view: &View,
        opacity: f32,
    ) -> Vec<Instance> {
        let load = |name: &str| models.load(name);
        let (mut out, mut lights) = (Vec::new(), Vec::new());
        let mut shared = Shared::default();
        for t in tiles {
            let Some(name) = t.model.as_ref() else { continue };
            let loaded = self
                .tile_cache
                .entry(name.clone())
                .or_insert_with(|| {
                    mg_render::guard::guarded(name, || {
                        let model = load(name)?;
                        let anims = anim::animations_scaled(&model, &load);
                        Some(Arc::new(Loaded::new(
                            name,
                            Arc::new(GpuModel::new(gpu, model)),
                            anims,
                        )))
                    })
                    .flatten()
                })
                .clone();
            if let Some(l) = loaded {
                self.tile(t, &l, view, &mut shared, &mut out, &mut lights);
            }
        }
        for i in &mut out {
            i.opacity = opacity;
        }
        out
    }

    /// Object `i`'s box in its own space: its models' (as it stands, in
    /// its pause), the arrow's, or a marker's.
    pub fn bounds(&self, area: &AreaModel, i: usize) -> (Vec3, Vec3) {
        let shown = self.objects.get(i).and_then(Option::as_ref);
        match shown {
            _ if self.as_arrow(&area.objects[i], shown) => crate::marker::arrow_bounds(),
            // (Nothing to see or to click: a light of an invisible model.)
            Some(s) if bare(s.bounds) => crate::pick::marker_bounds(area.objects[i].kind),
            Some(s) => s.bounds,
            None => crate::pick::marker_bounds(area.objects[i].kind),
        }
    }

    /// Object `i`'s models' box in its own space, as [`AreaScene::bounds`]
    /// has it, where a model of its own is drawn: `None` for one drawn as
    /// an arrow or a marker, a light too small to see, or a model not
    /// loaded yet.
    pub fn model_bounds(&self, area: &AreaModel, i: usize) -> Option<(Vec3, Vec3)> {
        let shown = self.objects.get(i).and_then(Option::as_ref);
        if self.as_arrow(area.objects.get(i)?, shown) {
            return None;
        }
        shown.map(|s| s.bounds).filter(|b| !bare(*b))
    }

    /// Whether object `i` is only a light: a placeable with a model too
    /// small to see whose appearance has a light (placeables.2da's
    /// `LightColor`), as the game's "Light, White" has, or whose model has
    /// the light node of a light Moonglow made (`mg_rules::lights`). Its
    /// light, if so.
    pub fn bare_light(&self, area: &AreaModel, i: usize) -> Option<BareLight> {
        let shown = self.objects.get(i).and_then(Option::as_ref)?;
        let o = area.objects.get(i)?;
        if o.kind != ObjectKind::Placeable || !bare(shown.bounds) {
            return None;
        }
        if let Some(light) = o.preview.as_ref()?.lights.first() {
            let reach = mg_render::PointLight::new(Vec3::ZERO, light.color, light.radius, false, 4);
            return Some(BareLight {
                color: light.color,
                on: light.on,
                reach: reach.cutoff,
                stock: true,
            });
        }
        // (A builder's own small lamp model is drawn as it is: a light
        // Moonglow made is nothing else.)
        if !mg_rules::lights::is_generated(&o.preview.as_ref()?.base.model) {
            return None;
        }
        let lamp = shown.composed.point_lights(glam::Mat4::IDENTITY).into_iter().next()?;
        Some(BareLight { color: lamp.color, on: true, reach: lamp.cutoff, stock: false })
    }

    fn pick_model(&self, area: &AreaModel, i: usize) -> Option<(&Arc<Shown>, Mat4)> {
        let shown = self.objects.get(i).and_then(Option::as_ref)?;
        let o = area.objects.get(i)?;
        if self.as_arrow(o, Some(shown)) || !shown.composed.has_meshes() {
            return None;
        }
        Some((shown, o.model_transform().inverse()))
    }

    fn ray_in_model(
        &self,
        area: &AreaModel,
        i: usize,
        ray: &crate::pick::Ray,
    ) -> Option<(&Arc<Shown>, Mat4, Vec3, Vec3)> {
        let (shown, inverse) = self.pick_model(area, i)?;
        let local = ray.transformed(inverse);
        Some((shown, inverse, local.origin, local.dir))
    }

    /// Prepare one object's live pose for a group of rays. This shares the
    /// skinned vertices across the bounds check and every ray. Returns
    /// `None` for objects without a model to meet, as [`Self::ray_hit_live`]
    /// does. For a single ray use that method directly.
    ///
    /// ```
    /// # fn pick(scene: &mg_area::AreaScene, area: &mg_area::AreaModel, live: &mg_area::Live,
    /// #         i: usize, center: &mg_area::pick::Ray, margin: &[mg_area::pick::Ray]) -> Option<f32> {
    /// let object = scene.prepare_pick_live(area, i, live)?;
    /// object.ray_hit(center).or_else(|| {
    ///     margin.iter().filter_map(|ray| object.ray_hit(ray)).min_by(f32::total_cmp)
    /// })
    /// # }
    /// ```
    pub fn prepare_pick_live(
        &self,
        area: &AreaModel,
        i: usize,
        live: &Live,
    ) -> Option<crate::pick::LivePick<'_>> {
        let (shown, inverse) = self.pick_model(area, i)?;
        let object = &area.objects[i];
        let posed = live_stance(object, shown, live);
        let model = shown.composed.prepare_pick(posed.as_ref().unwrap_or(&shown.stance));
        Some(crate::pick::LivePick { inverse, model, static_placeable: static_placeable(object) })
    }

    /// How far along `ray` it meets object `i`'s model itself (its
    /// triangles, as it stands: in its pause, where its box is), for a click that passes a wide box to reach
    /// what is behind. `None`: the object has no model to meet (a marker,
    /// an arrow, an emitter alone) and is picked by its box;
    /// `Some(None)`: the ray passes its model.
    pub fn ray_hit(
        &self,
        area: &AreaModel,
        i: usize,
        ray: &crate::pick::Ray,
    ) -> Option<Option<f32>> {
        self.ray_hit_visible(area, i, ray, None, None)
    }

    /// [`AreaScene::ray_hit`] of an object as [`Live`] has it: a keyed
    /// object added to `live` met in the pose it is drawn in
    /// ([`AreaScene::scene_live`]), as the game client picks a lying
    /// creature against its lying pose; the others as they stand.
    pub fn ray_hit_live(
        &self,
        area: &AreaModel,
        i: usize,
        ray: &crate::pick::Ray,
        live: &Live,
    ) -> Option<Option<f32>> {
        self.ray_hit_visible(area, i, ray, Some(live), None)
    }

    /// The nearest model hit visible through a view's wall cutaway.
    /// Project [`View::cutaway`] with [`mg_render::Cutaway::project`] once
    /// for this camera. Pass the same `live` as the scene if it has one.
    /// As in [`AreaScene::ray_hit`], `Some(None)` means no triangle was
    /// hit. For hits on tiles, apply [`mg_render::ProjectedCutaway::cuts`]
    /// directly to the world position.
    pub fn ray_hit_visible(
        &self,
        area: &AreaModel,
        i: usize,
        ray: &crate::pick::Ray,
        live: Option<&Live>,
        cutaway: Option<&mg_render::ProjectedCutaway>,
    ) -> Option<Option<f32>> {
        let (shown, _, origin, dir) = self.ray_in_model(area, i, ray)?;
        let object = &area.objects[i];
        let posed = live.and_then(|live| live_stance(object, shown, live));
        let stance = posed.as_ref().unwrap_or(&shown.stance);
        let keep = ray.visible_hits(static_placeable(object), cutaway);
        Some(shown.composed.ray_hit_in_where(stance, origin, dir, keep))
    }

    /// [`AreaScene::bounds`] of an object as [`Live`] has it: a keyed
    /// object added to `live` boxed in the pose it is drawn in (where it
    /// has models of its own to box); the others as they stand.
    pub fn bounds_live(&self, area: &AreaModel, i: usize, live: &Live) -> (Vec3, Vec3) {
        let posed = (self.model_bounds(area, i).is_some())
            .then(|| self.objects.get(i)?.as_ref())
            .flatten()
            .and_then(|shown| {
                let stance = live_stance(&area.objects[i], shown, live)?;
                Some(shown.composed.bounds_of(&stance))
            });
        posed.unwrap_or_else(|| self.bounds(area, i))
    }

    /// Every place `ray` crosses object `i`'s model (its triangles, as it
    /// stands), as [`AreaScene::ray_hit`] meets it: how far along, and the
    /// triangle's unit normal there in the area's space (up is `+Z`).
    /// `None`: the object has no model to cross.
    pub fn ray_crossings(
        &self,
        area: &AreaModel,
        i: usize,
        ray: &crate::pick::Ray,
    ) -> Option<Vec<(f32, Vec3)>> {
        let (shown, inverse, origin, dir) = self.ray_in_model(area, i, ray)?;
        let out_of = inverse.transpose();
        let crossings = shown.composed.ray_crossings_in(&shown.stance, origin, dir);
        Some(
            crossings
                .into_iter()
                .map(|(t, n)| (t, out_of.transform_vector3(n).normalize_or_zero()))
                .collect(),
        )
    }

    /// The particles of the placed objects with emitters (a campfire's
    /// flames, a portal, sparks: placeables that are nothing else show
    /// nothing without them), moved on by `dt` seconds and drawn for a
    /// camera with the view matrix `camera`. `sims` keeps each object's
    /// particles from frame to frame, by its kind and place in its own
    /// list (`object_place`) and its model; an object whose place moved
    /// (one before it in its list deleted or placed) takes its particles
    /// with it (`carry_over`), and those of objects no longer shown are
    /// dropped. The tiles' emitters follow.
    pub fn particles(
        &self,
        area: &AreaModel,
        view: &View,
        sims: &mut HashMap<SimKey, mg_render::particles::Particles>,
        dt: f32,
        camera: Mat4,
    ) -> Vec<mg_render::particles::ParticleBatch> {
        self.particles_and_chunks(area, view, sims, dt, camera).0
    }

    /// [`AreaScene::particles_and_chunks`] of the objects as [`Live`] has
    /// them: a keyed object's emitters follow what it plays and its time
    /// ([`AreaScene::step`]). Every keyed object's simulations, added or
    /// not, are kept by its key ([`SimKey`]). An attachment selected by
    /// [`Live::set_effect_particle_step`] takes its completed samples on
    /// each positive draw. A second view can keep its own `sims`.
    pub fn particles_live(
        &self,
        area: &AreaModel,
        view: &View,
        live: &Live,
        sims: &mut HashMap<SimKey, mg_render::particles::Particles>,
        dt: f32,
        camera: Mat4,
    ) -> (Vec<mg_render::particles::ParticleBatch>, Vec<Instance>) {
        self.particles_live_restarting(area, view, live, sims, dt, camera, &[])
    }

    /// Like [`Self::particles_live`], starting the placed objects in `restart`
    /// with no visible particles on this draw, even for a positive `dt`.
    /// Keep `sims` and omit the keys on the next draw to grow from here
    /// without the usual 20-second warmup. Keys not simulated this draw
    /// have no effect. The current pose and animation time are still
    /// sampled, so a trail starts here and a burst on this draw is skipped.
    /// Chunk models, attached effects and animations keep playing as usual.
    #[allow(clippy::too_many_arguments)]
    pub fn particles_live_restarting(
        &self,
        area: &AreaModel,
        view: &View,
        live: &Live,
        sims: &mut HashMap<SimKey, mg_render::particles::Particles>,
        dt: f32,
        camera: Mat4,
        restart: &[ObjectKey],
    ) -> (Vec<mg_render::particles::ParticleBatch>, Vec<Instance>) {
        self.particles_with(area, view, Some(live), sims, dt, camera, restart)
    }

    /// [`AreaScene::particles`], and the models their chunk emitters
    /// throw (a placeable's rubble, `chunkName`), where they are, to draw
    /// with the rest.
    pub fn particles_and_chunks(
        &self,
        area: &AreaModel,
        view: &View,
        sims: &mut HashMap<SimKey, mg_render::particles::Particles>,
        dt: f32,
        camera: Mat4,
    ) -> (Vec<mg_render::particles::ParticleBatch>, Vec<Instance>) {
        self.particles_with(area, view, None, sims, dt, camera, &[])
    }

    #[allow(clippy::too_many_arguments)]
    fn particles_with(
        &self,
        area: &AreaModel,
        view: &View,
        live: Option<&Live>,
        sims: &mut HashMap<SimKey, mg_render::particles::Particles>,
        dt: f32,
        camera: Mat4,
        restart: &[ObjectKey],
    ) -> (Vec<mg_render::particles::ParticleBatch>, Vec<Instance>) {
        let mut out = Vec::new();
        let mut chunks = Vec::new();
        let chunk = |c: mg_render::particles::Chunk| {
            let gm = self.chunk_models.get(&c.model)?.clone()?;
            Some(Instance::new(gm, c.transform))
        };
        let mut seen = std::collections::HashSet::new();
        // The objects with emitters, those nearest the view first: past
        // [`MAX_PARTICLE_OBJECTS`] the far ones go without.
        let eye = camera.inverse().w_axis.truncate();
        let emits = |n: &mg_mdl::Node| matches!(n.kind, mg_mdl::NodeKind::Emitter(_));
        // (Whether one emits is found once, as it is loaded: an area full
        // of creatures without emitters costs nothing more.)
        let emitting = (area.objects.iter().zip(&self.objects).enumerate())
            .filter(|(_, (o, shown))| {
                view.shows(o.kind) && shown.as_ref().is_some_and(|s| s.composed.emits())
            })
            .map(|(i, (o, _))| (i, o.position));
        let chosen = nearest(emitting, eye, MAX_PARTICLE_OBJECTS);
        // An object's simulations, one a model of it that emits (its base,
        // a tail, a held torch), by its place and its shown models' and
        // the model's number among them ([`source_key`]).
        let wanted: std::collections::HashSet<SimKey> = chosen
            .iter()
            .filter_map(|&i| {
                let shown = self.objects[i].as_ref()?;
                // (A keyed object's are its own: no other's to take.)
                area.objects[i].key.is_none().then_some(())?;
                let place = object_place(&area.objects[i]);
                Some(shown.composed.emitting_sources().map(move |s| source_key(place, shown, s)))
            })
            .flatten()
            .collect();
        for i in chosen {
            let (o, Some(shown)) = (&area.objects[i], &self.objects[i]) else { continue };
            let object = Arc::as_ptr(shown) as usize;
            if self.failed.borrow().contains(&object) {
                continue;
            }
            let c = &shown.composed;
            let name = o.preview.as_ref().map_or("an object", |p| p.base.model.as_str());
            let transform = o.model_transform();
            let place = object_place(o);
            let restarting = o.key.is_some_and(|k| restart.contains(&k));
            let now = live_now(o, shown, live);
            let player = o.key.and_then(|k| live?.player(k));
            let (animation, time) = match &now {
                // (A static placeable's model stands at its start, and its
                // emitters run on, as on the view's clock: on its own.)
                Some(_) if static_placeable(o) => {
                    (c.idle.as_deref(), player.map_or(view.time, |p| p.time()))
                }
                Some(now) => now.played(),
                None => (c.idle.as_deref(), view.time),
            };
            let drawn = mg_render::guard::guarded(name, || {
                let (mut batches, mut thrown) = (Vec::new(), Vec::new());
                let mut keys = Vec::new();
                for e in c.emitting(animation, time) {
                    let key = match o.key {
                        Some(k) => SimKey::keyed(k, e.source, e.model),
                        None => source_key(place, shown, e.source),
                    };
                    carry_over(sims, key, &wanted);
                    let (model, playing) = (e.model, e.animation);
                    let t = e.held_at.unwrap_or(time);
                    let (pose, at) = (&e.pose, transform * e.transform);
                    let new = !sims.contains_key(&key);
                    // (Each its own random numbers, by its number: emitters
                    // of one model side by side are no copies of one
                    // another.)
                    let seed = key.seed();
                    let sim = sims.entry(key).or_insert_with(|| {
                        mg_render::particles::Particles::new_seeded(model, seed)
                    });
                    sim.ground = o.position.z;
                    // On a restart only a model throwing chunks needs the
                    // warmup. The update after it consumes a loop's first step.
                    let warm = new && (!restarting || emitted_chunks(model).next().is_some());
                    for step in warmup(warm) {
                        sim.update(model, playing, t, step, pose, at);
                    }
                    match player.and_then(|p| p.loop_step()).filter(|_| e.held_at.is_none()) {
                        Some(s) => sim.update_looping(model, playing, t, dt, pose, at, s),
                        None => sim.update(model, playing, t, dt, pose, at),
                    }
                    if restarting {
                        sim.clear_non_chunk_particles();
                    } else {
                        batches.extend(sim.batches(model, playing, t, pose, at, camera));
                    }
                    thrown.extend(
                        sim.chunks(model, playing, t, pose, at).into_iter().filter_map(chunk),
                    );
                    keys.push(key);
                }
                (batches, thrown, keys)
            });
            match drawn {
                Some((batches, thrown, keys)) => {
                    seen.extend(keys);
                    out.extend(batches);
                    chunks.extend(thrown);
                }
                None => {
                    self.failed.borrow_mut().insert(object);
                }
            }
        }
        if let Some(live) = live {
            self.effect_particles(live, sims, dt, camera, &mut seen, &mut out);
        }
        // Cache tile poses keyed by `(loaded ptr, anim_loops)` across both
        // emitting tiles and source-light tiles for this frame.
        let mut tile_poses: HashMap<(usize, [bool; 3]), Arc<Vec<Mat4>>> = HashMap::new();
        fn tile_pose<'a>(
            cache: &mut HashMap<(usize, [bool; 3]), Arc<Vec<Mat4>>>,
            tile: &AreaTile,
            loaded: &'a Arc<Loaded>,
            view: &View,
        ) -> (Vec<(&'a Animation, &'a anim::Binding)>, Arc<Vec<Mat4>>) {
            let cache_key = (Arc::as_ptr(loaded) as usize, tile.anim_loops);
            let model = &*loaded.gpu.model;
            let layers = AreaScene::tile_layers(tile, loaded, view);
            let pose = cache
                .entry(cache_key)
                .or_insert_with(|| {
                    if layers.is_empty() {
                        Arc::new(loaded.gpu.rest.clone())
                    } else {
                        Arc::new(anim::Playing::new(model, &layers, view.time).pose(model))
                    }
                })
                .clone();
            (layers, pose)
        }
        // The tiles' own: a fountain's water, a forge's sparks. They emit
        // as the animations playing on the tile have them (its animation
        // loops switched on in Tile Properties, day or night). Those
        // nearest the view: past [`MAX_PARTICLE_TILES`] the far ones go
        // without (it was the first listed, wherever the camera was).
        // [`SceneCounts`] counts the nodes looked at and steps of the flame walk.
        let (mut scan_nodes, mut flame_steps) = (0, 0);
        // (Which tiles emit and which burn a flame, looked for again only
        // where the tiles or their models changed: [`KeptEmitters`].)
        let mut kept = self.kept_emitters.borrow_mut();
        if !kept.same(&area.tiles) {
            let tiles = || area.tiles.iter().zip(&self.tiles).enumerate();
            let emitting = tiles()
                .filter(|(_, (_, l))| {
                    l.as_ref().is_some_and(|l| {
                        let nodes = &l.gpu.model.nodes;
                        let at = nodes.iter().position(emits);
                        scan_nodes += at.map_or(nodes.len(), |i| i + 1);
                        at.is_some()
                    })
                })
                .map(|(i, _)| i)
                .collect();
            let lit = tiles()
                .filter(|(_, (tile, loaded))| {
                    flame_steps += 1;
                    loaded.as_ref().is_some_and(|loaded| {
                        tile.source_lights.iter().enumerate().any(|(slot, &v)| {
                            flame_steps += 1;
                            v > 0 && loaded.sources.get(slot).copied().flatten().is_some()
                        })
                    })
                })
                .map(|(i, _)| i)
                .collect();
            *kept = KeptEmitters { tiles: area.tiles.clone(), emitting, lit };
        }
        let emitting =
            kept.emitting.iter().map(|&i| (i, area.tiles[i].transform().w_axis.truncate()));
        for i in nearest(emitting, eye, MAX_PARTICLE_TILES) {
            let (tile, Some(loaded)) = (&area.tiles[i], &self.tiles[i]) else { continue };
            let model = &*loaded.gpu.model;
            // (Told apart from the objects' by counting down from the top.)
            let key = SimKey::placed((usize::MAX - i, Arc::as_ptr(loaded) as usize));
            if self.failed.borrow().contains(&key.at.1) {
                continue;
            }
            let name = tile.model.as_deref().unwrap_or("a tile");
            let transform = tile.transform();
            let drawn = mg_render::guard::guarded(name, || {
                let (layers, pose) = tile_pose(&mut tile_poses, tile, loaded, view);
                let new = !sims.contains_key(&key);
                // (Each its own random numbers, by its number: emitters of
                // one model side by side are no copies of one another.)
                let sim = sims.entry(key).or_insert_with(|| {
                    mg_render::particles::Particles::new_seeded(model, key.seed())
                });
                sim.ground = transform.w_axis.z;
                // Resolve each emitter against the original layers. Flattening
                // their nodes loses the parents that distinguish two emitters
                // with the same name. Warm up a new simulation at this pose.
                sim.step_layers(
                    model,
                    layers.iter().map(|&(a, _)| a),
                    view.time,
                    warmup(new).chain([dt]),
                    &pose,
                    transform,
                    camera,
                )
            });
            match drawn {
                Some((batches, thrown)) => {
                    seen.insert(key);
                    out.extend(batches);
                    chunks.extend(thrown.into_iter().filter_map(chunk));
                }
                None => {
                    self.failed.borrow_mut().insert(key.at.1);
                }
            }
        }
        // The tiles' source lights: a torch's flame is `fx_flame01`, which
        // is nothing but emitters (and a light): without them a torch on
        // a wall lit it and showed no flame. Those nearest the view first.
        if let Some(Some(flame)) = &self.flame {
            let model = &*flame.gpu.model;
            let mut burning: Vec<(f32, usize, usize, u8, Mat4)> = Vec::new();
            for &i in &kept.lit {
                flame_steps += 1;
                let (tile, Some(loaded)) = (&area.tiles[i], &self.tiles[i]) else { continue };
                let (_, pose) = tile_pose(&mut tile_poses, tile, loaded, view);
                let transform = tile.transform();
                for (slot, &value) in tile.source_lights.iter().enumerate() {
                    let node = loaded.sources.get(slot).copied().flatten();
                    let Some(node) = node.filter(|_| value > 0) else { continue };
                    let at = transform * Mat4::from_translation(anim::node_position(&pose, node));
                    let d = at.w_axis.truncate().distance_squared(eye);
                    burning.push((d, i, slot, value, at));
                }
            }
            burning.sort_by(|a, b| a.0.total_cmp(&b.0));
            burning.truncate(MAX_PARTICLE_OBJECTS);
            enum FlamePose<'a> {
                Missing,
                Failed,
                Ready(&'a Animation, Vec<Mat4>),
            }
            // Pose `fx_flame01` at most once per active intensity value.
            let mut flame_poses: HashMap<u8, FlamePose<'_>> = HashMap::new();
            for (_, i, slot, value, at) in burning {
                // (Told apart from the tiles' by counting down from the
                // middle: two a tile.)
                let key = SimKey::placed((
                    usize::MAX / 2 - 2 * i - slot,
                    Arc::as_ptr(&flame.gpu) as usize,
                ));
                if self.failed.borrow().contains(&key.at.1) {
                    continue;
                }
                let entry = flame_poses.entry(value).or_insert_with(|| {
                    let Some(playing) = flame.animation(&value.to_string()) else {
                        return FlamePose::Missing;
                    };
                    match mg_render::guard::guarded("fx_flame01", || {
                        anim::pose(model, playing, view.time)
                    }) {
                        Some(pose) => FlamePose::Ready(playing, pose),
                        None => FlamePose::Failed,
                    }
                });
                let (playing, pose) = match entry {
                    FlamePose::Missing => continue,
                    FlamePose::Failed => {
                        self.failed.borrow_mut().insert(key.at.1);
                        continue;
                    }
                    FlamePose::Ready(playing, pose) => (*playing, pose),
                };
                let drawn = mg_render::guard::guarded("fx_flame01", || {
                    let new = !sims.contains_key(&key);
                    let sim = sims.entry(key).or_insert_with(|| {
                        mg_render::particles::Particles::new_seeded(model, key.seed())
                    });
                    sim.ground = at.w_axis.z - 2.0;
                    if new {
                        let mut ahead = 0.0;
                        while ahead < 2.0 {
                            sim.update(model, Some(playing), view.time, 0.1, pose, at);
                            ahead += 0.1;
                        }
                    }
                    sim.update(model, Some(playing), view.time, dt, pose, at);
                    sim.batches(model, Some(playing), view.time, pose, at, camera)
                });
                match drawn {
                    Some(batches) => {
                        seen.insert(key);
                        out.extend(batches);
                    }
                    None => {
                        self.failed.borrow_mut().insert(key.at.1);
                    }
                }
            }
        }
        sims.retain(|k, _| seen.contains(k));
        self.counts.set(SceneCounts {
            scan_nodes,
            flame_steps,
            keys_cloned: 0,
            key_bytes: 0,
            particles: sims.values().map(mg_render::particles::Particles::count).sum(),
            quads: out.iter().map(|b| b.vertices.len() / 4).sum(),
            ..self.counts.get()
        });
        (out, chunks)
    }

    /// The animations playing on a tile, later ones over earlier: its
    /// default, day or night, and the animation loops switched on.
    /// Each with its binding to the tile's model, as it was loaded.
    fn tile_layers<'a>(
        tile: &AreaTile,
        loaded: &'a Loaded,
        view: &View,
    ) -> Vec<(&'a Animation, &'a anim::Binding)> {
        // (`TILE_ANIMATIONS`' places.)
        let mut names = vec![0, if view.night { 2 } else { 1 }];
        for (on, name) in tile.anim_loops.iter().zip([3, 4, 5]) {
            if *on {
                names.push(name);
            }
        }
        names.iter().filter_map(|&n| loaded.bound_at(loaded.tile[n]?)).collect()
    }

    /// The scene of `area` (the model these models were loaded for) as
    /// `view` shows it.
    pub fn scene(&self, area: &AreaModel, view: &View) -> Scene {
        self.scene_with(area, view, &[], None)
    }

    /// [`scene`](Self::scene) with the objects in `live` drawn as it has
    /// them: each in the pose of the last [`AreaScene::step`], what it
    /// plays and its own time (a static placeable stands at its idle's
    /// start, as the client plays none of one). The others are drawn as
    /// [`scene`](Self::scene) draws them; with an empty `live`, it is that
    /// scene.
    pub fn scene_live(&self, area: &AreaModel, view: &View, live: &Live) -> Scene {
        self.scene_with(area, view, &[], Some(live))
    }

    /// [`scene`](Self::scene), or [`scene_live`](Self::scene_live) with
    /// `live`, with grass controls for this picture alone. [`View::grass`]
    /// still determines whether grass is drawn and supplies the camera.
    /// Send the current movers each frame. Omit departed actors, or use
    /// an empty slice to leave only the wind.
    ///
    /// ```
    /// # use mg_area::{AreaModel, AreaScene, GrassMover, GrassOptions, Live, View};
    /// # fn draw(loaded: &AreaScene, area: &AreaModel, view: &View, live: &Live,
    /// #         feet: glam::Vec3, creature_index: u32) -> mg_render::Scene {
    /// let movers = [GrassMover { position: feet, radius: 0.85 }];
    /// let grass = GrassOptions { movers: &movers, distance: Some(30.0), soft_edge: 4.0 };
    /// let mut scene = loaded.scene_with_grass(area, view, Some(live), grass);
    /// // Each part of an area object carries its index in area.objects.
    /// for part in scene.instances.iter_mut().filter(|i| i.object == Some(creature_index)) {
    ///     part.suppress_reflections = true;
    /// }
    /// # scene
    /// # }
    /// ```
    pub fn scene_with_grass(
        &self,
        area: &AreaModel,
        view: &View,
        live: Option<&Live>,
        options: crate::GrassOptions<'_>,
    ) -> Scene {
        let mut scene = self.scene_with(area, view, &[], live);
        if let Some(sight) = view.grass {
            options.apply(&mut scene.instances, sight.eye);
        }
        scene
    }

    /// The authored length, in seconds, of the animation `name` as the
    /// keyed-or-not object at index `i` of `area` plays it: `name` after
    /// the object's `AnimationReplace` and a creature model's `c` name
    /// ([`Composed::play_name`]), looked up in its current look as a
    /// [`Player`](mg_preview::play::Player) does ([`Composed::timed_by`]):
    /// the model's own animations, then its supermodels', then a body
    /// part's. At speed 1 a one-shot of it takes this long. `None` for an
    /// index the area has not, an object with no model drawn, or a name
    /// none of those has.
    pub fn animation_length(&self, area: &AreaModel, i: usize, name: &str) -> Option<f32> {
        area.objects.get(i)?;
        let shown = self.objects.get(i)?.as_ref()?;
        asked_of(&shown.composed, Some(name)).map(|a| a.length)
    }

    /// Moves the time of what the objects in `live` play on by `dt`
    /// seconds (each at its speed; nothing reads a clock: the same steps
    /// give the same poses) and poses each for [`AreaScene::scene_live`]:
    /// blended from the pose drawn before what it plays changed, over the
    /// new animation's `transtime`. What it asks is looked up in the
    /// object's look through its `AnimationReplace`
    /// ([`Composed::play_name`]). Says what ended and what events were
    /// crossed ([`Notice`]), object by object in the order of their keys.
    /// An object `live` has that the area has not (not listed yet, or a
    /// marker) has its time moved on, its one-shots ending at once.
    /// Every object is posed; [`AreaScene::step_seen`] leaves out those
    /// out of a camera's sight.
    pub fn step(&self, area: &AreaModel, live: &mut Live, dt: f32) -> Vec<Notice> {
        self.step_seen(area, live, dt, None)
    }

    /// [`AreaScene::step`], posing only what may be seen: an object out of
    /// `sight` (as [`View::sight`] has it: give the view's) keeps the pose
    /// it had, its time running on; one holding still as it was (paused,
    /// held at a one-shot's end, a static placeable) keeps its pose too.
    /// Either is posed once where it has none of its look. A beam's
    /// endpoints are posed even outside the view so their hooks stay current.
    /// [`Usage::posed`] counts those posed anew.
    pub fn step_seen(
        &self,
        area: &AreaModel,
        live: &mut Live,
        dt: f32,
        sight: Option<&Sight>,
    ) -> Vec<Notice> {
        let at: HashMap<ObjectKey, usize> =
            (area.objects.iter().enumerate()).filter_map(|(i, o)| Some((o.key?, i))).collect();
        let mut notices = Vec::new();
        let mut heard = Vec::new();
        let mut posed = 0;
        // Either end of a visible beam can be outside the view. Its hook
        // still needs the pose from this step.
        let mut endpoints = std::collections::HashSet::<ObjectKey>::new();
        if sight.is_some() {
            for effect in live.effects.values() {
                endpoints.extend(effect.anchor.beam_keys());
            }
        }
        // (No wind: how an area's wind swings them in the client is not
        // read yet.)
        let wind = Vec3::ZERO;
        for (&key, e) in &mut live.objects {
            let shown = at.get(&key).and_then(|&i| {
                let shown = self.objects.get(i)?.as_ref()?;
                Some((&area.objects[i], shown))
            });
            let Some((o, shown)) = shown else {
                e.player.step(dt, &|_| None, &mut heard);
                notices.extend(heard.drain(..).map(|h| Notice::of(key, h)));
                continue;
            };
            let c = &shown.composed;
            let find = |n: Option<&str>| asked_of(c, n);
            e.player.step(dt, &find, &mut heard);
            notices.extend(heard.drain(..).map(|h| Notice::of(key, h)));
            // (What plays changed: the blend runs from the pose drawn last.)
            if e.player.changes() != e.changes {
                e.changes = e.player.changes();
                e.from = e.drawn.take().map(|d| d.pose);
            }
            let (animation, time) = played(o, c, &e.player);
            let look = Arc::as_ptr(shown) as usize;
            // (Holding still as it was, or out of sight: as it stood. Its
            // dangly meshes still swing on where it holds still; out of
            // sight they settle, to start again on their meshes once seen.)
            if let Some(d) = e.drawn.as_mut().filter(|d| d.look == look) {
                // Even a held animation needs its last sample after a blend
                // or a step that advanced playback without posing the model.
                let same = !d.stale
                    && e.from.is_none()
                    && d.animation == animation
                    && d.time.to_bits() == time.to_bits();
                if out_of(sight, o, shown) && !endpoints.contains(&key) {
                    d.stale = !same;
                    (d.animation, d.time) = (animation, time);
                    e.swing.settle();
                    continue;
                }
                if same {
                    // (Its meshes swung: on to rest. Else what moved them
                    // stands still, and so do they.)
                    if e.swing.swung() {
                        c.swing(&mut e.swing, &d.pose, dt, wind);
                    }
                    continue;
                }
            }
            posed += 1;
            let to = c.sample(animation.as_deref(), time);
            let pose = match (e.player.blend_weight(), &e.from) {
                (Some(w), Some(from)) => c.blend(from, &to, w),
                _ => {
                    e.from = None;
                    to
                }
            };
            c.swing(&mut e.swing, &pose, dt, wind);
            e.drawn = Some(Drawn { look, pose, animation, time, stale: false });
        }
        // (The effects after their objects: hung where this step put them.)
        posed += self.step_effects(area, &at, live, dt, &mut notices);
        self.posed.set((posed, self.posed.get().1));
        notices
    }

    /// [`scene`](Self::scene) without the tiles of index `hidden` (a
    /// preview shows others there).
    /// Where the tiles are (their middles, as their instances are placed)
    /// that would be drawn but failed: their models read and broken while
    /// built, or while posed. Those `hidden` (a brush's preview over them)
    /// are not.
    pub fn failed_tiles(&self, area: &AreaModel, hidden: &[usize]) -> Vec<Vec3> {
        let failed = self.failed.borrow();
        let hidden = hidden_tiles(area.tiles.len(), hidden);
        area.tiles
            .iter()
            .zip(&self.tiles)
            .enumerate()
            .filter(|(i, _)| hidden.get(*i) != Some(&true))
            .filter(|(_, (tile, loaded))| match loaded {
                Some(l) => failed.contains(&(Arc::as_ptr(l) as usize)),
                None => tile.model.as_ref().is_some_and(|m| self.broken.contains(m)),
            })
            .map(|(_, (tile, _))| tile.transform().w_axis.truncate())
            .collect()
    }

    pub fn scene_hiding(&self, area: &AreaModel, view: &View, hidden: &[usize]) -> Scene {
        self.scene_with(area, view, hidden, None)
    }

    fn scene_with(
        &self,
        area: &AreaModel,
        view: &View,
        hidden: &[usize],
        live: Option<&Live>,
    ) -> Scene {
        let mut instances = Vec::new();
        let mut lights = Vec::new();
        let mut shared = Shared::default();
        // What fails while it is posed is drawn no more (once noted), so
        // that it doesn't fail again every frame.
        let failed = |key: usize| self.failed.borrow().contains(&key);
        // (Each tile asked once whether it is hidden, of a list of flags:
        // a preview over every tile was the list gone through for each
        // tile, three times a frame.)
        let hidden = hidden_tiles(area.tiles.len(), hidden);
        let is_hidden = |i: usize| hidden.get(i) == Some(&true);
        // (A still tile's instances and lights as the scene before made
        // them, while nothing they are made of has changed: [`KeptTiles`].)
        let mut kept = self.kept_tiles.borrow_mut();
        let now = TilesNow {
            tiles: &area.tiles,
            hidden: &hidden,
            failed: self.failed.borrow().len(),
            view,
        };
        let remade = !kept.key.same(now);
        if remade {
            *kept = KeptTiles {
                key: TilesKey::of(now),
                tiles: vec![KeptTile::Unmade; area.tiles.len()],
            };
        }
        let (mut rebuilt, mut moving) = (0, 0);
        for (i, (tile, loaded)) in area.tiles.iter().zip(&self.tiles).enumerate() {
            let Some(loaded) = loaded.as_ref().filter(|_| !is_hidden(i)) else { continue };
            let key = Arc::as_ptr(loaded) as usize;
            if failed(key) {
                continue;
            }
            // (A still tile's copy runs nothing `guarded` would catch: it
            // was posed once under it, and a tile whose posing failed is
            // `failed`, left out above. `mg_render::guard::fail_on` fails
            // a model as it is built, in `update_with` and `update_tiles`,
            // which let go of the kept tiles: no kept tile outlives it.)
            if let Some(KeptTile::Still(drawn, lit)) = kept.tiles.get(i) {
                instances.extend(drawn.iter().cloned());
                lights.extend(lit.iter().cloned());
                shared.drawn += 1;
                continue;
            }
            // (Into the scene's own lists, not a pair of new ones for each
            // tile each frame: what a tile added before it failed goes.)
            let (drawn, lit) = (instances.len(), lights.len());
            let name = tile.model.as_deref().unwrap_or("a tile");
            let posed = mg_render::guard::guarded(name, || {
                self.tile(tile, loaded, view, &mut shared, &mut instances, &mut lights)
            });
            rebuilt += instances.len() - drawn;
            match posed {
                Some(moves) => {
                    moving += usize::from(moves);
                    if let Some(slot) = kept.tiles.get_mut(i) {
                        *slot = if moves {
                            KeptTile::Moves
                        } else {
                            KeptTile::Still(instances[drawn..].to_vec(), lights[lit..].to_vec())
                        };
                    }
                }
                None => {
                    instances.truncate(drawn);
                    lights.truncate(lit);
                    self.failed.borrow_mut().insert(key);
                }
            }
        }
        drop(kept);
        self.counts.set(SceneCounts {
            tiles: area.tiles.len(),
            tiles_drawn: shared.drawn,
            tiles_animated: shared.animated,
            tiles_moving: moving,
            instances_rebuilt: rebuilt,
            tiles_remade: usize::from(remade),
            ..self.counts.get()
        });
        if let Some(sight) = &view.grass {
            // (The tufts' tops where the wind has them now: a pose of the
            // grass's sway in each tile's own space, made once for each way
            // a tile is turned.)
            let sway = crate::grass::sway(area.lighting.wind_power, view.time);
            // (By the model's node count and the sway in its space.)
            type Swayed = (usize, Vec3, Arc<Vec<Mat4>>);
            let poses: RefCell<Vec<Swayed>> = RefCell::default();
            let swayed = |model: &GpuModel, transform: Mat4| {
                let local = transform.inverse().transform_vector3(sway);
                let nodes = model.rest.len();
                let mut poses = poses.borrow_mut();
                if let Some((_, _, pose)) = poses.iter().find(|p| p.0 == nodes && p.1 == local) {
                    return pose.clone();
                }
                let mut pose = model.rest.clone();
                if let Some(top) = pose.get_mut(crate::grass::SWAY_NODE) {
                    *top = Mat4::from_translation(local) * *top;
                }
                let pose = Arc::new(pose);
                poses.push((nodes, local, pose.clone()));
                pose
            };
            // (A tile that failed is left out with its grass: its ground
            // isn't drawn, and the tufts would stand over nothing.)
            let tile_failed = |i: usize| match self.tiles.get(i) {
                Some(Some(l)) => failed(Arc::as_ptr(l) as usize),
                _ => area.tiles[i].model.as_ref().is_some_and(|m| self.broken.contains(m)),
            };
            let left_out = |i: usize| is_hidden(i) || tile_failed(i);
            let tile = |i: usize, level: usize| {
                let grass = self.tile_grass[i].as_ref().filter(|_| !left_out(i))?;
                let model = grass.levels[level.min(grass.levels.len() - 1)].clone();
                let transform = area.tiles[i].transform();
                let pose = (sway != Vec3::ZERO).then(|| swayed(&model, transform));
                Some(Instance { grass: true, pose, ..Instance::new(model, transform) })
            };
            for draw in self.grass_in_sight(area, sight).iter() {
                match draw {
                    GrassDraw::Tile(i, level) => instances.extend(tile(*i, *level)),
                    // (Whole where it is made and none of it is hidden;
                    // else its tiles at the same level, the same tufts.)
                    GrassDraw::Chunk(key, tiles) => {
                        let whole = self.chunk_made(area, *key, tiles);
                        match whole.filter(|_| !tiles.iter().any(|&i| left_out(i))) {
                            Some(c) => instances.push(Instance {
                                grass: true,
                                ..Instance::new(c.model.clone(), c.at)
                            }),
                            None => {
                                let last = crate::grass::STEPS - 1;
                                instances.extend(tiles.iter().filter_map(|&i| tile(i, last)));
                            }
                        }
                    }
                }
            }
        }
        let lit_shadows = view.light_shadows_of(&area.lighting).is_some();
        let mut posed = 0;
        for (n, (o, shown)) in area.objects.iter().zip(&self.objects).enumerate() {
            if !view.shows(o.kind) {
                continue;
            }
            let transform = o.model_transform();
            if self.as_arrow(o, shown.as_ref()) {
                instances.extend(self.arrow_instance(transform));
                continue;
            }
            let Some(shown) = shown else { continue };
            let c = &shown.composed;
            // A waypoint's flag, a store's sign and a sound's speaker
            // are markers: in their own colours, unlit.
            let unlit = o.kind.is_marker();
            let time = object_time(o.kind, o.is_static, view);
            let key = Arc::as_ptr(shown) as usize;
            if failed(key) {
                continue;
            }
            let idle = c.idle.as_deref();
            // (A keyed object in `live`: as its last step posed it. One out
            // of sight that no step posed: as it stands at its idle's
            // start, the pose kept once, its time running on.)
            let now = live_now(o, shown, live);
            let unseen =
                !matches!(now, Some(Now::Posed(..))) && out_of(view.sight.as_ref(), o, shown);
            posed += usize::from(!unseen && !matches!(now, Some(Now::Posed(..))));
            let (drawn, animation, time) = match &now {
                Some(Now::Posed(d, swing)) => {
                    let a = d.animation.as_deref();
                    (c.instances_swung(&d.pose, swing, a, d.time, transform), a, d.time)
                }
                _ if unseen => {
                    let (a, t) = now.as_ref().map_or((idle, time), Now::played);
                    (c.instances(idle, 0.0, transform), a, t)
                }
                Some(Now::Asked(a, t)) => {
                    (c.instances(a.as_deref(), *t, transform), a.as_deref(), *t)
                }
                None => (c.instances(idle, time, transform), idle, time),
            };
            let lit = if view.lit {
                let name = o.preview.as_ref().map_or("an object", |p| p.base.model.as_str());
                let Some(lit) = mg_render::guard::guarded(name, || {
                    c.point_lights_at(animation, time, transform)
                }) else {
                    self.failed.borrow_mut().insert(key);
                    continue;
                };
                lit
            } else {
                Vec::new()
            };
            // The sun's shadows: cast by static placeables with the tiles;
            // by what moves (creatures, dynamic placeables, doors) where
            // creature shadows are asked for, as the client's Creature
            // Shadow Detail governs them (Best: they cast; Fast and Off:
            // none); falling on static placeables.
            let casts = match o.kind {
                ObjectKind::Placeable if o.is_static => view.shadows,
                ObjectKind::Placeable | ObjectKind::Door | ObjectKind::Creature => {
                    view.creature_shadows
                }
                _ => false,
            };
            // The lights' shadows: cast by what moves, as the sun's are by
            // Creature Shadows (a lamp post from the other lamps that cast,
            // as the client's: `batch10_casting_lights`' `kinds`).
            let from_lights = lit_shadows
                && match o.kind {
                    ObjectKind::Creature | ObjectKind::Door => true,
                    ObjectKind::Placeable => !o.is_static,
                    _ => false,
                };
            instances.extend(drawn.into_iter().map(|i| Instance {
                unlit,
                casts_shadows: casts && i.casts_shadows,
                casts_light_shadows: from_lights && i.casts_shadows,
                // (A placeable's or a door's: capped at High, by the owner's
                // ruling, "high cost for placeables: cap".)
                light_shadow_capped: o.kind != ObjectKind::Creature,
                // (Its parts are one object: one shadow from a light.)
                object: Some(n as u32),
                receives_shadows: o.is_static,
                static_placeable: static_placeable(o),
                ..i
            }));
            // (Its own lights: it casts no shadow from them.)
            lights.extend(lit.into_iter().map(|l| PointLight { object: Some(n as u32), ..l }));
        }
        if let Some(live) = live {
            self.effect_instances(area, view, live, &mut instances, &mut lights);
        }
        if !view.lit {
            lights.clear();
        }
        let l = &area.lighting;
        let sky = l.sky(view.night);
        // The player's light, where the area is dim (by its sun's or
        // moon's light, as shown).
        if let (true, Some((at, facing))) = (view.lit, view.player) {
            lights.extend(crate::player_light::of(at, facing, &sky));
        }
        let light = area_light(sky, l.direction(view.night), view.lit);
        // The tile border: in the area's light, in half its sun's diffuse
        // color, as the client draws it; casting no shadow, nor receiving
        // one (the sun's shadow map is for the area).
        if view.border {
            let material = crate::border::material(light.diffuse);
            for (b, loaded) in area.border.iter().zip(&self.border) {
                let Some(loaded) = loaded else { continue };
                instances.push(Instance {
                    tile: true,
                    casts_shadows: false,
                    material: Some(material),
                    ..Instance::new(loaded.gpu.clone(), b.transform)
                });
            }
        }
        let fog = view.fog.then(|| fog_from(l, view.night, view.camera));
        // The skybox, with Sky or the tile border on.
        let sky = self.sky[usize::from(view.night)].clone().filter(|_| view.sky || view.border);
        // What lies past everything drawn: the fog's color, as the client
        // clears to it (an area without a skybox shows it past its tile
        // border, whatever its fog amount: `notes_tile_border.md`), where
        // the fog, the tile border or a skybox is shown; else black, as in
        // Aurora.
        let background = if view.fog || view.border || sky.is_some() {
            self::fog(l, view.night).color.to_array()
        } else {
            [0.0; 3]
        };
        self.posed.set((self.posed.get().0, posed));
        Scene {
            instances,
            lights,
            lighting: None,
            area: light,
            fog,
            background,
            particles: Vec::new(),
            env_map: l.env_map.clone(),
            // (On the ground where the camera looks: `View::ground`.)
            // Over a sky, the fade in the fog's colour (whether or not the
            // fog is shown).
            sky_fade: (sky.as_ref())
                .and(self.sky_fade.clone())
                .map(|m| (Instance::new(m, sky_ground(view)), self::fog(l, view.night).color)),
            sky: sky.map(|m| Instance::new(m, sky_ground(view))),
            lines: Vec::new(),
            line_shapes: Vec::new(),
            fills: Vec::new(),
            boxes: Vec::new(),
            outlines: Vec::new(),
            // (Water ripples whether or not the objects' animations play,
            // as the tiles' animations go on.)
            time: view.time,
            environment: environment(l, view.script_uniforms),
            cutaway: view.cutaway,
            shadows: view.shadows_of(l),
            light_shadows: view.light_shadows_of(l),
            light_shadows_by_day: !view.night,
        }
    }

    /// A tile's model as `view` shows it playing the tile's animations:
    /// what every tile of the model playing the same shares.
    fn posed_tile(tile: &AreaTile, loaded: &Loaded, view: &View) -> PosedTile {
        let model = &loaded.gpu.model;
        let layers = Self::tile_layers(tile, loaded, view);
        // (The animations' keys gathered once, for the pose, the lights
        // and the meshes.)
        let playing = anim::Playing::new(model, &layers, view.time);
        let pose = (!layers.is_empty()).then(|| Arc::new(playing.pose(model)));
        let lamps = {
            let pose: &[Mat4] = pose.as_deref().map_or(&loaded.gpu.rest, |p| p);
            playing.lamps(model, pose)
        };
        // Source lights: the flame at the tile's `sl1`/`sl2` node.
        let sources = loaded.sources;
        let mut state = (!layers.is_empty()).then(|| playing.mesh_state(&loaded.gpu));
        // Fade Geometry: the fading meshes aren't drawn, but cast their
        // shadows (as the game's faded roofs still do).
        if view.fade {
            let fades = |m: &mg_render::model::GpuMesh| {
                matches!(&model.nodes[m.node].kind,
                    mg_mdl::NodeKind::Mesh(mesh) if mesh.tilefade == 1)
            };
            if loaded.gpu.meshes.iter().any(fades) {
                let s = state.get_or_insert_with(|| mg_render::scene::MeshState::new(&loaded.gpu));
                for (o, m) in s.meshes.iter_mut().zip(&loaded.gpu.meshes) {
                    if fades(m) {
                        o.hidden = true;
                    }
                }
            }
        }
        PosedTile { pose, state: state.map(Arc::new), lamps, sources }
    }

    fn tile(
        &self,
        tile: &AreaTile,
        loaded: &Arc<Loaded>,
        view: &View,
        shared: &mut Shared,
        instances: &mut Vec<Instance>,
        lights: &mut Vec<PointLight>,
    ) -> bool {
        let transform = tile.transform();
        let key = (Arc::as_ptr(loaded) as usize, tile.anim_loops);
        let posed = match shared.tiles.get(&key) {
            Some(posed) => posed.clone(),
            None => {
                let posed = Arc::new(Self::posed_tile(tile, loaded, view));
                shared.tiles.insert(key, posed.clone());
                posed
            }
        };
        shared.drawn += 1;
        shared.animated += usize::from(posed.pose.is_some());
        // (Whether it moves as the clock goes: its animations play, or a
        // flame burns at it.)
        let mut moves = posed.pose.is_some();
        let pose: &[Mat4] = posed.pose.as_deref().map_or(&loaded.gpu.rest, |p| p);
        let color = |row: u8| self.colors.get(usize::from(row)).copied();
        let main_light = |slot: usize| color(tile.main_lights[slot.min(1)]);
        lights.extend(posed.lamps.iter().filter_map(|l| l.placed(transform, &main_light)));
        // Source lights: the flame at the tile's `sl1`/`sl2` node.
        if let Some(Some(flame)) = &self.flame {
            moves |= (tile.source_lights.iter().zip(posed.sources))
                .any(|(&value, node)| value != 0 && node.is_some());
            for (slot, &value) in tile.source_lights.iter().enumerate() {
                if value == 0 {
                    continue;
                }
                let Some(node) = posed.sources[slot] else { continue };
                let at = transform * Mat4::from_translation(anim::node_position(pose, node));
                let burning = shared.flames.entry(value).or_insert_with(|| {
                    let a = flame.animation(&value.to_string())?;
                    let pose = anim::pose(&flame.gpu.model, a, view.time);
                    let lamps = anim::lamps_layers(&flame.gpu.model, &[a], view.time, &pose);
                    Some(Arc::new(PosedFlame { pose: Arc::new(pose), lamps }))
                });
                let Some(burning) = burning else { continue };
                lights.extend(burning.lamps.iter().filter_map(|l| l.placed(at, &|_| None)));
                // (An effect: the game casts no shadow of it.)
                instances.push(Instance {
                    pose: Some(burning.pose.clone()),
                    casts_shadows: false,
                    ..Instance::new(flame.gpu.clone(), at)
                });
            }
        }
        // The model's `replace_tex`, drawn with the tile's replacement
        // (where the model has one: every tile without the field takes
        // row 0, and the game's models but one have none).
        let replaced = loaded.gpu.model.draws_texture(crate::REPLACE_TEX);
        let textures = tile.replace_texture.as_ref().filter(|_| replaced).map(|t| {
            Arc::new(std::collections::HashMap::from([(crate::REPLACE_TEX.to_string(), t.clone())]))
        });
        instances.push(Instance {
            pose: posed.pose.clone(),
            state: posed.state.clone(),
            textures,
            tile: true,
            receives_shadows: true,
            casts_shadows: view.shadows,
            ..Instance::new(loaded.gpu.clone(), transform)
        });
        moves
    }

    /// What the last scene ([`AreaScene::scene`] and the others) and the
    /// last particles ([`AreaScene::particles`] and the others) went
    /// through: the tiles' part is the scene's, the rest the particles'.
    pub fn counts(&self) -> SceneCounts {
        self.counts.get()
    }

    /// What the loaded models use (Area Statistics): distinct tile and
    /// object models, their meshes and triangles, the GPU memory of their
    /// vertex and index buffers, and the distinct textures they name.
    pub fn usage(&self) -> Usage {
        let mut models: Vec<&Arc<GpuModel>> = Vec::new();
        let tiles: Vec<&Arc<Loaded>> = {
            let mut t: Vec<&Arc<Loaded>> = self.tiles.iter().flatten().collect();
            t.sort_by_key(|l| Arc::as_ptr(l));
            t.dedup_by_key(|l| Arc::as_ptr(l));
            t
        };
        models.extend(tiles.iter().map(|l| &l.gpu));
        let mut objects: Vec<&Arc<Shown>> = self.objects.iter().flatten().collect();
        objects.sort_by_key(|s| Arc::as_ptr(s));
        objects.dedup_by_key(|s| Arc::as_ptr(s));
        for o in &objects {
            models.extend(o.composed.models());
        }
        let mut u =
            Usage { tile_models: tiles.len(), object_models: objects.len(), ..Usage::default() };
        let mut textures: Vec<&str> = Vec::new();
        for m in models {
            for mesh in &m.meshes {
                u.meshes += 1;
                u.triangles += mesh.index_count as usize / 3;
                // (Its own share of the buffers it lies in, with others.)
                let vertex = std::mem::size_of::<mg_render::model::Vertex>() as u64;
                u.buffer_bytes +=
                    u64::from(mesh.vertex_count) * vertex + u64::from(mesh.index_count) * 4;
                if let Some(t) = &mesh.material.texture {
                    textures.push(t);
                }
            }
        }
        textures.sort_unstable();
        textures.dedup();
        u.textures = textures.len();
        u.posed = self.posed.get().0 + self.posed.get().1;
        u
    }
}

/// A placed light with nothing to see ([`AreaScene::bare_light`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BareLight {
    /// Its color: lightcolor.2da's values, or the model's light's.
    pub color: Vec3,
    /// It shines (**Illuminated**: a model's light always does).
    pub on: bool,
    /// Where its light ends, meters.
    pub reach: f32,
    /// Its light is its appearance's (`LightColor`: the game's lights,
    /// whose color Light Color changes), not its model's.
    pub stock: bool,
}

/// The animation a playback asking `n` (`None`: the idle) of `c` times
/// itself by: what [`AreaScene::step`] gives its players and
/// [`AreaScene::animation_length`] reads the length of.
fn asked_of<'a>(c: &'a Composed, n: Option<&str>) -> Option<&'a Animation> {
    match n {
        Some(n) => c.timed_by(Some(&c.play_name(n))),
        None => c.timed_by(None),
    }
}

/// An object's models, from `cache` if an object that looks the same
/// loaded them (what could not be loaded named in `missing`).
fn shown(
    gpu: &Gpu,
    cache: &mut Looks<Shown>,
    preview: Option<&mg_preview::Preview>,
    load: &dyn Fn(&str) -> Option<Arc<Model>>,
) -> (Option<Arc<Shown>>, Option<Arc<Vec<String>>>) {
    let Some(p) = preview else { return (None, None) };
    let (shown, missing) = cache.get(format!("{p:?}"), || {
        let c = Composed::new(gpu, p, load);
        let missing = match &c {
            Some(c) => c.missing.clone(),
            None => vec![p.base.model.clone()],
        };
        let shown = c.map(|composed| {
            // As it stands in the area: in its pause (a dragon at
            // rest lies stretched out, wings spread).
            let stance = composed.stance(composed.idle.as_deref(), 0.0);
            let bounds = composed.bounds_of(&stance);
            // (A model of nothing drawn is the size of what it holds
            // undrawn, where that is something: the invisible
            // object's box, as Aurora outlines it.)
            let hidden = (!composed.has_meshes() || bare(bounds))
                .then(|| composed.hidden_bounds())
                .flatten();
            let bounds = hidden.filter(|h| h.0.is_finite() && h.1.is_finite()).unwrap_or(bounds);
            Shown { composed, bounds, stance }
        });
        (shown, missing)
    });
    (shown, Some(missing))
}

/// What the game's shaders read of the area: its flags and wind, and
/// the script uniforms: `script` where a view gives them
/// ([`View::script_uniforms`]), else the wallpaper's tint its script sets
/// (strength 0 without one, as it sets for an area without its local).
pub(crate) fn environment(
    l: &Lighting,
    script: Option<mg_render::ScriptUniforms>,
) -> mg_render::Environment {
    let mut e = mg_render::Environment::from_are(l.flags, l.wind_power);
    match script {
        Some(script) => e.script = script,
        None => {
            if let Some(c) = l.wallpaper {
                e.script.set_vec(mg_rules::tint::WALLPAPER_UNIFORM, mg_rules::tint::uniform(c));
            }
        }
    }
    e
}

/// lightcolor.2da's colours (RED, GREEN, BLUE) by row.
fn light_colors(game: &GameData) -> Vec<Vec3> {
    let Ok(t) = game.table("lightcolor") else { return Vec::new() };
    (0..t.len())
        .map(|row| {
            let c = |col| t.get(row, col).and_then(|v| v.trim().parse::<f32>().ok()).unwrap_or(0.0);
            Vec3::new(c("RED"), c("GREEN"), c("BLUE"))
        })
        .collect()
}

/// The sun's or moon's light (towards `direction`, else the game's own
/// direction), or with the lighting off the working light.
fn area_light(sky: crate::Sky, direction: Option<Vec3>, lit: bool) -> AreaLight {
    if lit {
        AreaLight::from_are(sky.ambient, sky.diffuse, direction.unwrap_or_else(sun_direction))
    } else {
        working_light()
    }
}

/// The light of a view with the area's lighting off: bright and white
/// from everywhere, with enough from the sun's side to show shapes.
fn working_light() -> AreaLight {
    AreaLight {
        ambient: Vec3::splat(0.75_f32.powf(2.2)),
        diffuse: Vec3::splat(0.5_f32.powf(2.2)),
        direction: sun_direction(),
    }
}

/// The direction towards the sun and moon: the game's default (towards
/// 4000, 4500, 7000).
fn sun_direction() -> Vec3 {
    Vec3::new(4000.0, 4500.0, 7000.0).normalize()
}

/// Where the skybox and its fade stand ([`mg_render::Scene::sky`]): on
/// the ground where the view's camera looks ([`View::ground`]), the
/// renderer putting them about the camera's eye from there.
fn sky_ground(view: &View) -> glam::Mat4 {
    glam::Mat4::from_translation(Vec3::new(0.0, 0.0, view.ground))
}

/// How far the game's camera stands from the player as a player enters
/// an area (its distance as the client keeps it, metres, in the terms of
/// `SetCameraFacing`'s distance; the eye Moonglow draws that camera from
/// is `mg_render::Camera::GAME_ENTRY`'s, the same 20 m): the camera the fog's start
/// is given for by [`fog`].
pub const GAME_CAMERA: f32 = 20.0;

/// The area's fog as the client sets it for its camera at [`GAME_CAMERA`]
/// ([`fog_from`]).
pub fn fog(l: &Lighting, night: bool) -> Fog {
    fog_from(l, night, GAME_CAMERA)
}

/// The area's fog as the client sets it for its camera `camera` metres
/// from the player (its fog uniforms read back in `client_render.rs`'s
/// `fog_uniforms_match_the_client` and `night_fog::fog_start_follows_the_camera`):
/// always on, by day and at night, ending at `FogClipDist` and starting
/// The fog starts at the camera distance plus 10 m minus `FogAmount`,
/// capped at one meter before its end. With an amount of 12, the start
/// moves from 18 m to 3.5 m as the camera moves from 20 m to 5.5 m.
/// A negative start is behind the camera. The color is in gamma space.
///
/// `camera` is the distance as the client keeps it: a script's
/// `SetCameraFacing` distance (what the readings were taken against), not
/// the eye distance fitted to draw that camera with
/// `mg_render::Camera::game` (5.0 m for the script's 5.5, 11 for 12, 19
/// for the entry camera's 20: no rule turns one into the other yet).
pub fn fog_from(l: &Lighting, night: bool, camera: f32) -> Fog {
    let sky = l.sky(night);
    let end = l.fog_clip;
    let start = (30.0 - f32::from(sky.fog_amount) + camera - GAME_CAMERA).min(end - 1.0);
    let c = sky.fog_color;
    let ch = |shift: u32| ((c >> shift) & 0xFF) as f32 / 255.0;
    Fog { start, end, color: Vec3::new(ch(0), ch(8), ch(16)) }
}

/// What a keyed object in `live` is drawn in: the pose of its last step,
/// where that was of the look it has now; else (not stepped since it was
/// added or re-dressed) what it plays, at its time, posed as it is drawn.
enum Now<'a> {
    Posed(&'a Drawn, &'a mg_preview::compose::Swing),
    Asked(Option<String>, f32),
}

impl Now<'_> {
    /// The animation and the time.
    fn played(&self) -> (Option<&str>, f32) {
        match self {
            Now::Posed(d, _) => (d.animation.as_deref(), d.time),
            Now::Asked(a, t) => (a.as_deref(), *t),
        }
    }
}

/// Whether object `o`, shown as `shown`, is wholly out of `sight`
/// ([`View::sight`]): its box as it stands, grown to twice its size (what
/// its animations may reach: an arm swung, wings spread), where it is.
/// None is without a sight, or with a box that is nowhere.
fn out_of(sight: Option<&Sight>, o: &AreaObject, shown: &Shown) -> bool {
    let Some(sight) = sight else { return false };
    let (min, max) = shown.bounds;
    if !(min.is_finite() && max.is_finite()) || bare(shown.bounds) {
        return false;
    }
    let t = o.model_transform();
    let scale = t
        .x_axis
        .truncate()
        .length()
        .max(t.y_axis.truncate().length())
        .max(t.z_axis.truncate().length());
    let centre = t.transform_point3((min + max) * 0.5);
    sight.frustum.hides(centre, (max - min).length() * scale)
}

fn live_now<'a>(o: &AreaObject, shown: &Arc<Shown>, live: Option<&'a Live>) -> Option<Now<'a>> {
    let key = o.key?;
    let live = live?;
    if let Some(d) = live.drawn(key, Arc::as_ptr(shown) as usize) {
        return Some(Now::Posed(d, live.swing(key)?));
    }
    let (animation, time) = played(o, &shown.composed, live.player(key)?);
    Some(Now::Asked(animation, time))
}

/// How a keyed object added to `live` stands as it is drawn: its pose's
/// stance; `None` for the others.
fn live_stance(
    o: &AreaObject,
    shown: &Arc<Shown>,
    live: &Live,
) -> Option<mg_preview::compose::Stance> {
    let c = &shown.composed;
    Some(match live_now(o, shown, Some(live))? {
        Now::Posed(d, _) => c.stance_posed(&d.pose),
        Now::Asked(a, t) => c.stance(a.as_deref(), t),
    })
}

/// The animation (after the object's replacements: [`Composed::play_name`];
/// its idle while none plays) and the time a keyed object is posed at. A
/// static placeable stands at its idle's start whatever is asked, as the
/// client plays no animation of one ([`object_time`]).
fn played(
    o: &AreaObject,
    c: &Composed,
    player: &mg_preview::play::Player,
) -> (Option<String>, f32) {
    if static_placeable(o) {
        return (c.idle.clone(), 0.0);
    }
    let animation = match player.animation() {
        Some(a) => Some(c.play_name(a).into_owned()),
        None => c.idle.clone(),
    };
    (animation, player.time())
}

/// The time a placed object's models are posed at: the view's while it
/// animates, else their start. A static placeable holds its start too, as
/// the client plays no animation of one (its `default`'s keys stood still
/// where a dynamic copy's played: `client_render.rs`'s
/// `reading_static_placeable_default_animation`); its emitters run either
/// way (`reading_static_placeable_emitters`).
fn object_time(kind: ObjectKind, is_static: bool, view: &View) -> f32 {
    let still = kind == ObjectKind::Placeable && is_static;
    if view.animate && !still { view.time } else { 0.0 }
}

/// Where a camera sees the whole area from above, for a first view.
pub fn overview(area: &AreaModel) -> mg_render::Camera {
    let (w, h) = area.size();
    let centre = Vec3::new(w / 2.0, h / 2.0, 0.0);
    let span = w.max(h).max(TILE_SIZE);
    mg_render::Camera::orbit(centre, span * 1.2, -std::f32::consts::FRAC_PI_2, 55f32.to_radians())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A small model lying flat is nothing to see (the game's
    /// `dag_invisible`, a square of 0.2 m, a light's), and is picked by a
    /// marker's box; a small one with height (a potion, 0.15 by 0.27 by
    /// 0.15 m) is something, and by its own.
    #[test]
    fn only_a_small_flat_model_is_bare() {
        let square = (Vec3::new(-0.1, -0.1, 0.0), Vec3::new(0.1, 0.1, 0.0));
        let potion = (Vec3::new(-0.076, 0.007, -0.077), Vec3::new(0.077, 0.274, 0.076));
        let floor = (Vec3::new(-2.0, -2.0, 0.0), Vec3::new(2.0, 2.0, 0.0));
        assert!(bare(square));
        assert!(!bare(potion));
        assert!(!bare(floor), "flat, but large");
        assert!(bare((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN))), "no vertex");
    }

    /// A look is kept while an object has it and a few updates after:
    /// fifty colors passed over one placeable leave a handful, not fifty
    /// (each was a set of GPU buffers, kept until the tab closed).
    #[test]
    fn looks_no_object_has_are_let_go() {
        let mut looks: Looks<u32> = Looks::default();
        // Two objects that keep their looks, and one that changes its own.
        let fixed = [looks.get("chair".into(), || (Some(1), vec![])), {
            looks.get("ghost".into(), || (None, vec!["c_ghost99".into()]))
        }];
        let mut made = 0;
        let mut held = looks.get("tint 0".into(), || (Some(100), vec![]));
        let mut gone = 0;
        for color in 1..=50u32 {
            let was = held.0.as_ref().map(|l| Arc::as_ptr(l) as usize);
            held = looks.get(format!("tint {color}"), || {
                made += 1;
                (Some(100 + color), vec![])
            });
            let swept = looks.sweep();
            assert!(!swept.contains(&was.unwrap()), "let go no sooner than a few updates on");
            assert!(looks.kept.len() <= 3 + LOOKS_KEPT as usize, "{}", looks.kept.len());
            gone += swept.len();
        }
        assert_eq!(made, 50);
        assert_eq!(gone, 51 - LOOKS_KEPT as usize, "the rest let go, each once");
        // What objects have stays, the one that draws nothing by its
        // missing models; and the same look asked for again is the same.
        assert!(looks.kept.contains_key("chair") && looks.kept.contains_key("ghost"));
        let again = looks.get("tint 50".into(), || unreachable!("kept"));
        assert!(Arc::ptr_eq(again.0.as_ref().unwrap(), held.0.as_ref().unwrap()));
        // Once no object has them, they go too; one asked for meanwhile
        // (the blueprint about to be placed, each frame) stays.
        drop((fixed, held, again));
        for _ in 0..=LOOKS_KEPT {
            looks.get("chair".into(), || unreachable!("kept"));
            looks.sweep();
        }
        assert_eq!(looks.kept.keys().collect::<Vec<_>>(), ["chair"]);
    }

    /// What is missing is what the area's tiles and objects name now and
    /// could not be loaded: an object given another appearance, or
    /// deleted, takes its missing model off the list (the status line
    /// said "1 missing" until the tab was opened again).
    #[test]
    fn missing_models_are_those_named_now() {
        let (a, b) = ("tst01_a01".to_string(), "tst01_b02".to_string());
        let tiles = [(Some(&a), true), (Some(&b), false), (None, false), (Some(&b), false)];
        let none: Arc<Vec<String>> = Arc::default();
        let gone = Arc::new(vec!["plc_x99".to_string()]);
        let parts = Arc::new(vec!["pmh0_head300".to_string(), "plc_x99".to_string()]);
        let objects = [Some(none.clone()), None, Some(gone), Some(parts)];
        assert_eq!(
            missing_models(tiles.into_iter(), &objects),
            ["plc_x99", "pmh0_head300", "tst01_b02"]
        );
        // The placeable gone and the creature's head found: the tile's alone.
        let objects = [Some(none.clone()), None, Some(none)];
        assert_eq!(missing_models(tiles.into_iter(), &objects), ["tst01_b02"]);
        assert!(missing_models([(Some(&a), true)].into_iter(), &[]).is_empty());
    }

    /// The kept tiles ([`KeptTiles`]) are made anew where what they are
    /// made of changes: a tile edited (its model, place, turn, height,
    /// lights, animation loops, texture), a tile hidden, a model failing,
    /// and the view's shadows, fade and night switches; and not where the
    /// camera, the clock, the player or what the view shows of the objects
    /// change. (A model loaded anew, and the flame, are not in the key:
    /// `update_tiles` and `update_with`, which load them, let go of the
    /// kept tiles first; `kept_tiles_follow_every_change_as_a_scene_made_afresh`
    /// in `tests/scene_updates.rs`, with a GPU.)
    #[test]
    fn kept_tiles_are_made_anew_for_what_they_are_made_of_alone() {
        let tile = |i: usize| AreaTile {
            index: i,
            column: i as u32,
            row: 0,
            id: 0,
            model: Some("tile".into()),
            height: 0,
            orientation: 0,
            main_lights: [1; 2],
            source_lights: [0; 2],
            anim_loops: [false; 3],
            replace_texture: None,
            position: Vec3::new(10.0 * i as f32, 0.0, 0.0),
        };
        let tiles: Vec<AreaTile> = (0..3).map(tile).collect();
        let view = View {
            time: 0.0,
            night: false,
            fog: true,
            lit: true,
            show: [true; 9],
            animate: true,
            fade: false,
            grass: None,
            sight: None,
            shadows: true,
            creature_shadows: true,
            light_shadows: false,
            border: false,
            sky: true,
            camera: GAME_CAMERA,
            ground: 0.0,
            player: None,
            script_uniforms: None,
            cutaway: None,
        };
        let now = |tiles: &'static [AreaTile], hidden: &'static [bool], failed, view| TilesNow {
            tiles,
            hidden,
            failed,
            view,
        };
        let tiles: &'static [AreaTile] = Vec::leak(tiles);
        let view: &'static View = Box::leak(Box::new(view));
        let key = TilesKey::of(now(tiles, &[], 0, view));
        assert!(key.same(now(tiles, &[], 0, view)), "as it was");
        // Kept: the camera, the clock, the player, what shows of the
        // objects, the fog.
        let kept = [
            View { camera: GAME_CAMERA * 2.0, ..*view },
            View { time: 12.5, ..*view },
            View { player: Some((Vec3::ONE, 1.0)), ..*view },
            View { show: [false; 9], creature_shadows: false, ..*view },
            View { fog: false, ground: 3.0, ..*view },
        ];
        for v in kept {
            assert!(key.same(now(tiles, &[], 0, Box::leak(Box::new(v)))), "{v:?}");
        }
        // Made anew: the view's shadows, fade and night.
        let anew = [
            View { shadows: false, ..*view },
            View { fade: true, ..*view },
            View { night: true, ..*view },
        ];
        for v in anew {
            assert!(!key.same(now(tiles, &[], 0, Box::leak(Box::new(v)))), "{v:?}");
        }
        // A tile edited, each way.
        let edits: [fn(&mut AreaTile); 8] = [
            |t| t.model = Some("other".into()),
            |t| t.position.z += 5.0,
            |t| t.orientation = 1,
            |t| t.height = 1,
            |t| t.main_lights[1] = 7,
            |t| t.source_lights[0] = 3,
            |t| t.anim_loops[2] = true,
            |t| t.replace_texture = Some("tex".into()),
        ];
        for (n, edit) in edits.iter().enumerate() {
            let mut edited = tiles.to_vec();
            edit(&mut edited[1]);
            assert!(!key.same(now(Vec::leak(edited), &[], 0, view)), "edit {n}");
        }
        // A tile hidden, and a model failing.
        assert!(!key.same(now(tiles, &[false, true, false], 0, view)), "a tile hidden");
        assert!(!key.same(now(tiles, &[], 1, view)), "a model failed");
        // The tiles with emitters and flames: found again for a tile
        // edited each way, kept while the tiles are as they were.
        let found = KeptEmitters { tiles: tiles.to_vec(), ..KeptEmitters::default() };
        assert!(found.same(tiles), "as they were");
        for (n, edit) in edits.iter().enumerate() {
            let mut edited = tiles.to_vec();
            edit(&mut edited[2]);
            assert!(!found.same(&edited), "edit {n}");
        }
        assert!(!found.same(&tiles[..2]), "a tile fewer");
    }

    /// The tiles a preview hides as flags by tile, the same tiles as the
    /// list names (those past the area's last are none of its).
    #[test]
    fn hidden_tiles_are_flags_by_tile() {
        assert!(hidden_tiles(1024, &[]).is_empty(), "nothing hidden: nothing made");
        let mask = hidden_tiles(6, &[4, 1, 4, 9]);
        assert_eq!(mask, [false, true, false, false, true, false]);
        let every: Vec<usize> = (0..1024).collect();
        assert!(hidden_tiles(1024, &every).iter().all(|h| *h));
    }

    /// Particles are kept by an object's kind and place in its own list:
    /// a creature placed moves no placeable's, and a placeable deleted
    /// before others leaves theirs going, each with its own model's.
    #[test]
    fn particles_stay_with_their_objects_when_places_move() {
        use std::collections::HashSet;
        let object = |kind: ObjectKind, index: usize| {
            AreaObject::placed(kind, index, &mg_gff::Struct::new(0))
        };
        // (Kinds apart, whatever their places.)
        let candle = object_place(&object(ObjectKind::Placeable, 3));
        assert_ne!(candle, object_place(&object(ObjectKind::Creature, 3)));
        assert_eq!(candle, object_place(&object(ObjectKind::Placeable, 3)));
        assert!(object_place(&object(ObjectKind::Store, usize::MAX)) < usize::MAX / 4);
        // A hundred placeables with emitters, each of its own model (its
        // address); the particles of each are its number.
        let place = |i: usize| object_place(&object(ObjectKind::Placeable, i));
        let mut sims: HashMap<SimKey, usize> =
            (0..100).map(|i| (SimKey::placed((place(i), 1000 + i)), i)).collect();
        // Placeable 3 is deleted: those after it are one place up.
        let now: Vec<(SimKey, usize)> = (0..100)
            .filter(|i| *i != 3)
            .map(|i| (SimKey::placed((place(if i > 3 { i - 1 } else { i }), 1000 + i)), i))
            .collect();
        let wanted: HashSet<SimKey> = now.iter().map(|(k, _)| *k).collect();
        for (key, _) in &now {
            carry_over(&mut sims, *key, &wanted);
        }
        for (key, was) in &now {
            assert_eq!(sims.get(key), Some(was), "its own particles, not begun again");
        }
        // A creature of the same model at a placeable's old place takes
        // none of theirs.
        let creature = SimKey::placed((object_place(&object(ObjectKind::Creature, 98)), 1099));
        carry_over(&mut sims, creature, &wanted);
        assert!(!sims.contains_key(&creature));
        // Of several of one model (candles), the one left over is taken.
        let mut same: HashMap<SimKey, usize> =
            (0..5).map(|i| (SimKey::placed((place(i), 7)), i)).collect();
        let wanted: HashSet<SimKey> = (0..4).map(|i| SimKey::placed((place(i), 7))).collect();
        carry_over(&mut same, SimKey::placed((place(2), 7)), &wanted);
        assert_eq!(same.len(), 5, "what is where it was stays");
    }

    /// The emitters given particles are the nearest the camera, objects'
    /// and tiles' alike: a large area's tiles with emitters were the
    /// first 128 listed, the south-west's, wherever the camera was.
    #[test]
    fn the_emitters_nearest_the_camera_get_particles() {
        // A row of 300 tiles' places, west to east, the eye at the east end.
        let places = (0..300).map(|i| (i, Vec3::new(i as f32 * 10.0 + 5.0, 5.0, 0.0)));
        let eye = Vec3::new(3000.0, 5.0, 20.0);
        let chosen = nearest(places, eye, MAX_PARTICLE_TILES);
        assert_eq!(chosen.len(), MAX_PARTICLE_TILES);
        assert_eq!(chosen[0], 299, "the nearest first");
        assert!(chosen.iter().all(|&i| i >= 300 - MAX_PARTICLE_TILES), "{chosen:?}");
        // Fewer than the most: all of them; ties in the order of the list.
        let two = [(5, Vec3::X), (2, -Vec3::X)].into_iter();
        assert_eq!(nearest(two, Vec3::ZERO, 8), vec![2, 5]);
    }

    /// A static placeable stands still at its animation's start while
    /// everything else plays (`object_time`).
    #[test]
    fn a_static_placeable_plays_no_animation() {
        let view = View {
            time: 7.5,
            night: false,
            fog: false,
            lit: true,
            show: [true; 9],
            animate: true,
            fade: false,
            grass: None,
            sight: None,
            shadows: false,
            creature_shadows: false,
            light_shadows: false,
            border: false,
            sky: true,
            camera: GAME_CAMERA,
            ground: 0.0,
            player: None,
            script_uniforms: None,
            cutaway: None,
        };
        assert_eq!(object_time(ObjectKind::Placeable, true, &view), 0.0);
        assert_eq!(object_time(ObjectKind::Placeable, false, &view), 7.5);
        assert_eq!(object_time(ObjectKind::Creature, false, &view), 7.5);
        let still = View { animate: false, ..view };
        assert_eq!(object_time(ObjectKind::Creature, false, &still), 0.0);
    }

    /// The fog's start follows the game's camera: the client's fog
    /// uniforms read back (`client_render.rs`'s `night_fog` readings,
    /// 2026-11-19, game 89.8193.37) for its camera that far from the
    /// player, by day and at night alike: (fog amount, clip, camera) and
    /// the client's start and end.
    #[test]
    fn the_fog_starts_nearer_for_a_nearer_camera() {
        let client = [
            // The Shard of The Domains of Dread at night, its camera
            // (SetCameraFacing(90, 5.5, 84)), and nearer and farther.
            (12, 22.0, 5.5, 3.5, 22.0),
            (12, 22.0, 8.0, 6.0, 22.0),
            (12, 22.0, 12.0, 10.0, 22.0),
            (12, 22.0, 20.0, 18.0, 22.0),
            (12, 45.0, 5.5, 3.5, 45.0),
            (12, 45.0, 8.0, 6.0, 45.0),
            (12, 45.0, 20.0, 18.0, 45.0),
            // Past the clip, at most a metre before it.
            (12, 22.0, 25.0, 21.0, 22.0),
            (0, 45.0, 5.5, 15.5, 45.0),
            (0, 45.0, 12.0, 22.0, 45.0),
            (0, 45.0, 20.0, 30.0, 45.0),
            // Past the entry camera's 20 m it goes on moving back.
            (0, 45.0, 25.0, 35.0, 45.0),
            (0, 60.0, 25.0, 35.0, 60.0),
            (12, 45.0, 16.0, 14.0, 45.0),
            (30, 45.0, 8.0, -12.0, 45.0),
            // The camera as a player enters (fog_uniforms_match_the_client).
            (10, 45.0, GAME_CAMERA, 20.0, 45.0),
            (0, 25.0, GAME_CAMERA, 24.0, 25.0),
        ];
        for (amount, clip, camera, start, end) in client {
            for night in [false, true] {
                let sky =
                    crate::Sky { fog_amount: amount, fog_color: 0x0040_3020, ..Default::default() };
                let l = Lighting {
                    sun: sky,
                    moon: sky,
                    is_night: night,
                    day_night_cycle: false,
                    fog_clip: clip,
                    sky_box: 0,
                    env_map: None,
                    shadow_opacity: 0,
                    flags: 1,
                    wind_power: 0,
                    sun_direction: None,
                    moon_direction: None,
                    wallpaper: None,
                };
                let f = fog_from(&l, night, camera);
                let what = format!("amount {amount}, clip {clip}, camera {camera}");
                assert!((f.start - start).abs() < 0.01 && f.end == end, "{what}: {f:?}");
                assert_eq!(f.color, Vec3::new(0x20 as f32, 0x30 as f32, 0x40 as f32) / 255.0);
                let sky = Lighting { sky_box: 1, ..l };
                assert_eq!(fog_from(&sky, night, camera), f, "{what} with a skybox");
            }
        }
        // `fog` is the fog for the camera as a player enters.
        let l = Lighting {
            sun: crate::Sky { fog_amount: 12, ..Default::default() },
            moon: crate::Sky { fog_amount: 12, ..Default::default() },
            is_night: true,
            day_night_cycle: false,
            fog_clip: 22.0,
            sky_box: 0,
            env_map: None,
            shadow_opacity: 0,
            flags: 1,
            wind_power: 0,
            sun_direction: None,
            moon_direction: None,
            wallpaper: None,
        };
        assert_eq!(fog(&l, true), fog_from(&l, true, GAME_CAMERA));
    }

    #[test]
    fn with_the_lighting_off_a_dark_area_is_evenly_lit() {
        // A black night.
        let night = crate::Sky::default();
        let lit = area_light(night, None, true);
        assert_eq!((lit.ambient, lit.diffuse), (Vec3::ZERO, Vec3::ZERO));
        // Off: bright and white, whatever the area's colours.
        let red = crate::Sky { ambient: 0x0000_00FF, diffuse: 0x0000_0040, ..night };
        let off = area_light(night, None, false);
        assert_eq!(off, area_light(red, Some(Vec3::X), false));
        assert!(off.ambient.min_element() > 0.5 && off.ambient.x == off.ambient.z);
        assert!(off.diffuse.min_element() > 0.0);
    }

    /// The sun's shadows by day where Sun Shadows are on, the moon's at
    /// night where Moon Shadows are, as opaque as Shadow Opacity, ending
    /// their fade at the fog clip; none for the other, at no opacity, with
    /// the lighting or the view's shadows off.
    #[test]
    fn shadows_follow_the_time_of_day_s_flag_and_the_opacity() {
        let l = Lighting {
            sun: crate::Sky { shadows: true, ..Default::default() },
            moon: crate::Sky { shadows: false, ..Default::default() },
            is_night: false,
            day_night_cycle: false,
            fog_clip: 60.0,
            sky_box: 0,
            env_map: None,
            shadow_opacity: 30,
            flags: 0,
            wind_power: 0,
            sun_direction: None,
            moon_direction: None,
            wallpaper: None,
        };
        let day = View {
            time: 0.0,
            night: false,
            fog: false,
            lit: true,
            show: [true; 9],
            animate: false,
            fade: false,
            grass: None,
            sight: None,
            shadows: true,
            creature_shadows: true,
            light_shadows: false,
            border: false,
            sky: true,
            camera: GAME_CAMERA,
            ground: 0.0,
            player: None,
            script_uniforms: None,
            cutaway: None,
        };
        let s = day.shadows_of(&l).unwrap();
        assert_eq!((s.opacity, s.fade_limit), (0.3, 60.0));
        let night = View { night: true, ..day };
        assert_eq!(night.shadows_of(&l), None);
        let moonlit = Lighting {
            sun: crate::Sky { shadows: false, ..l.sun },
            moon: crate::Sky { shadows: true, ..l.moon },
            ..l.clone()
        };
        assert!(night.shadows_of(&moonlit).is_some() && day.shadows_of(&moonlit).is_none());
        assert_eq!(day.shadows_of(&Lighting { shadow_opacity: 0, ..l.clone() }), None);
        assert_eq!(View { lit: false, ..day }.shadows_of(&l), None);
        // (Creatures alone cast them too.)
        assert!(View { shadows: false, ..day }.shadows_of(&l).is_some());
        let none = View { shadows: false, creature_shadows: false, ..day };
        assert_eq!(none.shadows_of(&l), None);
        // The lights' only where asked, and where the area has no sun's or
        // moon's at the time.
        let lamps = View { light_shadows: true, ..day };
        assert_eq!(day.light_shadows_of(&l), None);
        assert_eq!(lamps.light_shadows_of(&l), None);
        let s = View { night: true, ..lamps }.light_shadows_of(&l).unwrap();
        assert_eq!((s.opacity, s.fade_limit), (0.3, 60.0));
        assert!(lamps.light_shadows_of(&moonlit).is_some());
        assert_eq!(View { lit: false, ..lamps }.light_shadows_of(&moonlit), None);
    }

    /// Light Shadows are cast only where Creature Shadows are on, as the
    /// client's Creature Shadow Detail Off takes the lights' shadows away
    /// too (the review's R4, the owner's decision): with Creature Shadows
    /// off, no scene asks for them and no creature casts one, Light
    /// Shadows left as they were.
    #[test]
    fn light_shadows_are_on_only_where_creature_shadows_are() {
        for (creature, light, cast) in
            [(true, true, true), (true, false, false), (false, true, false), (false, false, false)]
        {
            assert_eq!(View::light_shadows_cast(creature, light), cast, "{creature} {light}");
        }
        let l = Lighting {
            sun: crate::Sky::default(),
            moon: crate::Sky::default(),
            is_night: true,
            day_night_cycle: false,
            fog_clip: 60.0,
            sky_box: 0,
            env_map: None,
            shadow_opacity: 50,
            flags: 0,
            wind_power: 0,
            sun_direction: None,
            moon_direction: None,
            wallpaper: None,
        };
        let both = View {
            time: 0.0,
            night: true,
            fog: false,
            lit: true,
            show: [true; 9],
            animate: false,
            fade: false,
            grass: None,
            sight: None,
            shadows: true,
            creature_shadows: true,
            light_shadows: true,
            border: false,
            sky: true,
            camera: GAME_CAMERA,
            ground: 0.0,
            player: None,
            script_uniforms: None,
            cutaway: None,
        };
        assert!(both.light_shadows_of(&l).is_some());
        let lights_alone = View { creature_shadows: false, ..both };
        assert_eq!(lights_alone.light_shadows_of(&l), None);
        assert!(lights_alone.light_shadows, "kept as the builder left it");
    }

    #[test]
    fn settle_evicts_removed_tile_walkmesh_grass_and_chunk_caches() {
        let mut scene = AreaScene::default();
        scene.tile_cache.insert("keep_tile".into(), None);
        scene.tile_cache.insert("keep_border".into(), None);
        scene.tile_cache.insert("old_tile".into(), None);
        scene.broken.insert("old_tile".into());
        scene.broken.insert("keep_tile".into());
        scene.walkmesh_cache.insert("keep_tile".into(), None);
        scene.walkmesh_cache.insert("old_tile".into(), None);
        scene.grass_cache.insert(("keep_tile".into(), 0), None);
        scene.grass_cache.insert(("old_tile".into(), 0), None);
        scene.chunk_models.insert("old_chunk".into(), None);

        let tile = |model: &str| AreaTile {
            index: 0,
            column: 0,
            row: 0,
            id: 0,
            model: Some(model.into()),
            height: 0,
            orientation: 0,
            main_lights: [0; 2],
            source_lights: [0; 2],
            anim_loops: [false; 3],
            replace_texture: None,
            position: Vec3::ZERO,
        };
        let area = AreaModel {
            tileset: None,
            width: 1,
            height: 1,
            height_step: 5.0,
            tiles: vec![tile("keep_tile")],
            objects: Vec::new(),
            hooks: Vec::new(),
            lighting: crate::Lighting {
                sun: crate::Sky::default(),
                moon: crate::Sky::default(),
                is_night: false,
                day_night_cycle: false,
                fog_clip: 45.0,
                sky_box: 0,
                env_map: None,
                shadow_opacity: 0,
                flags: 0,
                wind_power: 0,
                sun_direction: None,
                moon_direction: None,
                wallpaper: None,
            },
            grass: Vec::new(),
            border: vec![crate::border::BorderTile {
                model: "keep_border".into(),
                transform: Mat4::IDENTITY,
            }],
            edge_table_missing: false,
            problems: Vec::new(),
        };
        scene.settle(&area);
        assert!(scene.tile_cache.contains_key("keep_tile"));
        assert!(scene.tile_cache.contains_key("keep_border"));
        assert!(!scene.tile_cache.contains_key("old_tile"));
        assert!(!scene.broken.contains("old_tile") && scene.broken.contains("keep_tile"));
        assert!(!scene.walkmesh_cache.contains_key("old_tile"));
        assert!(!scene.grass_cache.contains_key(&("old_tile".into(), 0)));
        assert!(!scene.chunk_models.contains_key("old_chunk"));
    }
}
