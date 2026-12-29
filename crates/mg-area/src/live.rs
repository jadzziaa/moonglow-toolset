//! What an area's objects play at run time, for a game client: each keyed
//! object's own [`Player`] (`mg_preview::play`) and the pose it was drawn
//! in, held by the caller beside the area and its scene, as the particle
//! simulations are ([`crate::SimKey`]). The area's values
//! ([`crate::AreaModel`]) stay what is saved; nothing here is.
//!
//! A client gives the objects it lists a key of its own
//! ([`crate::AreaObject::key`], an [`ObjectKey`]), [`Live::add`]s each as
//! it is listed (its idle runs on its own clock from then: two creatures
//! listed apart stay apart, as in the game client), asks what each plays
//! ([`Live::play`] and the rest), and each frame steps the time
//! ([`crate::AreaScene::step`], which says what ended and what events
//! were crossed) and draws ([`crate::AreaScene::scene_live`]). An object
//! with no key, or not added, is drawn as the area view draws it: in its
//! idle, at [`crate::View::time`].
//!
//! ```no_run
//! # fn frame(gpu: &mg_render::Gpu, game: &mg_rules::GameData) {
//! use mg_area::{AreaModel, AreaScene, Live, Notice, ObjectKey, View};
//! use mg_preview::play::{Mode, Play, Then};
//! # let mut area: AreaModel = unimplemented!();
//! let scene = AreaScene::new(gpu, game, &area);
//! let mut live = Live::default();
//! let door = ObjectKey(7); // the server's id for it, as `area.objects[i].key`
//! live.add(door);
//! live.play(door, Play::new("opening1", Mode::Once(Then::Hold)));
//! for notice in scene.step(&area, &mut live, 1.0 / 60.0) {
//!     if let Notice::Ended { object, .. } = notice {
//!         // Opened: it now stands open, its idle `opened1`.
//!         let i = area.position_of(object).unwrap();
//!         area.objects[i].set_state(1);
//!         // (`scene.update_objects(gpu, game, &area, &[i])`: its look anew.)
//!         live.stop(object);
//!     }
//! }
//! let drawn = scene.scene_live(&area, &View::of(&area), &live);
//! # }
//! ```

use std::collections::BTreeMap;

use std::sync::Arc;

use glam::Mat4;
use mg_preview::compose::{Composed, Pose, Swing};
use mg_preview::play::{Heard, Mode, Play, Player, Then};
use mg_preview::vfx;

use crate::scene::{Anchor, ParticleSteps};

/// A caller's key for an object of an area (a game client's: the
/// server's object id), kept on the object ([`crate::AreaObject::key`])
/// and by what runs for it: its playback ([`Live`]) and its particles
/// ([`crate::SimKey`]). It stays with the object as others before it are
/// added or taken out, where its place in the area's objects moves.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ObjectKey(pub u64);

/// What happened as [`crate::AreaScene::step`] moved the time on, in the
/// order it happened (object by object, in the order of their keys).
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Notice {
    /// An animation played once came to its end, and what its
    /// [`mg_preview::play::Then`] says took over. `animation` is the name
    /// asked ([`Play::animation`]), not the one played for it.
    Ended { object: ObjectKey, animation: String },
    /// The playing animation's time crossed one of its model's events
    /// (`event 0.5 hit`): each time it does, a loop's at each round. Of
    /// the idle, its `animation` is the idle's name.
    Event { object: ObjectKey, animation: String, name: String },
    /// A visual effect ended. Heard once, even if particles remain.
    /// An instant effect played out, a projectile arrived, a beam lost
    /// an endpoint or the caller ended the effect with [`Live::remove_effect`]
    /// or [`Live::finish_effect`]. `object` is `None` for locations, beams
    /// and projectiles.
    EffectEnded { object: Option<ObjectKey>, effect: EffectKey },
}

impl Notice {
    /// The object it is of, if any.
    pub fn object(&self) -> Option<ObjectKey> {
        match self {
            Notice::Ended { object, .. } | Notice::Event { object, .. } => Some(*object),
            Notice::EffectEnded { object, .. } => *object,
        }
    }

    pub(crate) fn of(object: ObjectKey, heard: Heard) -> Notice {
        match heard {
            Heard::Ended { animation } => Notice::Ended { object, animation },
            Heard::Event { animation, name } => Notice::Event { object, animation, name },
        }
    }
}

/// A caller's key for one occurrence of an effect. Object effects are
/// keyed by object and effect together. Locations, beams and projectiles
/// share a separate set of keys. Give simultaneous occurrences distinct
/// keys even when their models and endpoints are identical.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EffectKey(pub u64);

/// The objects playing at run time, by key ([`crate::live`]), and the
/// visual effects on them and at locations.
#[derive(Debug, Default)]
pub struct Live {
    pub(crate) objects: BTreeMap<ObjectKey, Entry>,
    /// By the object they are on (`None`: at a location) and their key.
    pub(crate) effects: BTreeMap<(Option<ObjectKey>, EffectKey), Effect>,
    /// Particles living out their lives after their models are gone.
    pub(crate) leftovers: Vec<Leftover>,
    /// Distinguishes successive uses of the same key in a particle cache.
    serial: u64,
}

/// The last pose of a gone model. Its particles live out their lives
/// there under a separate [`crate::scene::SimKey`]. In the client the
/// elemental shield's particles lasted up to 2 s after removal, including
/// a 1 s cessation (`client_render`'s `reading_fired_effect_lifetimes`).
#[derive(Debug)]
pub(crate) struct Leftover {
    pub(crate) serial: u64,
    /// The effect's model it was: its object, the effect and the model's
    /// number in it, which its particles were kept by.
    pub(crate) from: (Option<ObjectKey>, EffectKey, usize),
    pub(crate) composed: Arc<Composed>,
    pub(crate) world: Mat4,
    pub(crate) animation: Option<String>,
    pub(crate) time: f32,
    /// Final boundaries still to be taken by each view before stopping.
    pub(crate) particle_steps: ParticleSteps,
    /// Seconds since its model went: it is let go after
    /// [`LEFTOVER_LONGEST`] whether or not its particles were drawn.
    pub(crate) age: f32,
    /// Stays with the model until all views let go of their particles.
    pub(crate) simulations: mg_render::particles::SimulationGroup,
}

/// The longest a gone model's particles are kept to live out, seconds
/// (where they are never drawn, or live longer).
pub(crate) const LEFTOVER_LONGEST: f32 = 30.0;

/// How long a fired effect's model stands after its `impact`, held at its
/// last frame (its emitters still making particles), before it goes with
/// its particles, seconds: read in the client as 2.9 to 3.0 s by a clock
/// in the picture (`client_render`'s `reading_fired_effect_clock`: after
/// impacts of 0.97 and 12 s), and within that by the sticks of
/// `reading_fired_effect_lifetimes` (impacts of 1 and 2.5 s, at a
/// location and on an object alike).
pub(crate) const FIRED_HOLD: f32 = 3.0;

/// How long a model fired on an object stands where it plays nothing (a
/// duration row's model with no `impact`, applied as instant: its
/// `duration` not played), seconds: read in the client as 3.6 to 4.4 s,
/// the while of a 1 s impact and its hold beside it, whatever the length
/// of the `duration` it did not play (0.5 or 2.5 s: `client_render`'s
/// `reading_effect_model_pairs`; 3.4 to 4.4 s in
/// `reading_fired_effect_lifetimes`).
pub(crate) const STILL_STAND: f32 = 1.0 + FIRED_HOLD;

/// How long an effect applied to an object lasts
/// ([`crate::AreaScene::apply_effect`]), as the game's duration types.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectDuration {
    /// `DURATION_TYPE_INSTANT`: fired, its models gone by themselves once
    /// played and stood their while ([`Notice::EffectEnded`]).
    Instant,
    /// `DURATION_TYPE_TEMPORARY` or `PERMANENT`. A lasting row plays until
    /// [`Live::remove_effect`] or [`Live::finish_effect`]. The caller tracks
    /// the time for a temporary effect. An `F` or `P` row still fires once.
    Lasting,
}

/// A visual effect applied ([`crate::AreaScene::apply_effect`]): its
/// models, each with its own player, and its light.
#[derive(Debug)]
pub(crate) struct Effect {
    pub(crate) serial: u64,
    /// Its `visualeffects.2da` row. A travel model has none.
    pub(crate) row: Option<u32>,
    /// A duration effect (`D`): it lasts until it is removed.
    pub(crate) lasting: bool,
    pub(crate) models: Vec<EffectModel>,
    /// A lighting effect's light, in its object's space as it stands
    /// ([`mg_preview::compose::Composed::effect_lamps`]).
    pub(crate) lamps: Vec<mg_render::anim::Lamp>,
    pub(crate) anchor: Anchor,
    /// Removed: its models play their `cessation`, or are gone.
    pub(crate) removed: bool,
}

/// One model of an effect, hung on a hook of its object.
#[derive(Debug)]
pub(crate) struct EffectModel {
    pub(crate) composed: Arc<Composed>,
    /// The object's base model's node the hook is (`None`: its origin).
    pub(crate) node: Option<usize>,
    /// Turned with the hook, not only placed at it.
    pub(crate) follow: bool,
    pub(crate) player: Player,
    /// Only attached models opted into fixed particle sampling have a
    /// second playback clock. The model and its lamps always use `player`.
    pub(crate) particle_steps: ParticleSteps,
    pub(crate) simulations: mg_render::particles::SimulationGroup,
    /// Played out, or removed without a `cessation`: drawn no more.
    pub(crate) gone: bool,
    /// Seconds a fired model has stood held after its `impact`
    /// ([`FIRED_HOLD`]), or still where it plays nothing.
    pub(crate) held: f32,
    /// How long it stands where it plays nothing and is not lasting: 0
    /// (gone at once) or [`STILL_STAND`].
    pub(crate) still: f32,
    /// Where the last step put it and its pose there: `None` while its
    /// object is not in the area.
    pub(crate) drawn: Option<EffectDrawn>,
    /// Its dangly meshes, as its own animation swings them.
    pub(crate) swing: Swing,
}

/// An effect's model as a step posed it.
#[derive(Debug)]
pub(crate) struct EffectDrawn {
    /// A moving effect's launch frame, drawn without prewarming particles.
    pub(crate) first: bool,
    pub(crate) world: Mat4,
    pub(crate) pose: Pose,
    pub(crate) animation: Option<String>,
    pub(crate) time: f32,
}

/// One object's playback and the pose it was drawn in.
#[derive(Debug, Default)]
pub(crate) struct Entry {
    pub(crate) player: Player,
    /// [`Player::changes`] as last stepped: when it moves, a blend starts
    /// from the pose drawn then.
    pub(crate) changes: u64,
    /// The pose a blend runs from.
    pub(crate) from: Option<Pose>,
    /// The pose of the last step, and what it was made of.
    pub(crate) drawn: Option<Drawn>,
    /// How its dangly meshes swing, stepped with its pose
    /// ([`Composed::swing`]).
    pub(crate) swing: Swing,
}

/// A pose made by a step, of a look.
#[derive(Debug)]
pub(crate) struct Drawn {
    /// The look's address ([`crate::AreaScene`]'s shown models): a pose of
    /// another look (the object re-dressed since) is not drawn.
    pub(crate) look: usize,
    pub(crate) pose: Pose,
    /// Playback moved on out of sight while the pose stayed for shadows.
    pub(crate) stale: bool,
    /// The animation played (after the object's replacements) and the
    /// time in it: what the meshes' state, its lights and its emitters
    /// take.
    pub(crate) animation: Option<String>,
    pub(crate) time: f32,
}

impl Live {
    /// Clears playback and all effects, including pending beams, flights
    /// and lingering particles. Call on every area reset, even when
    /// reentering the same area. The next particle draw drops old effects.
    pub fn reset(&mut self) {
        self.objects.clear();
        self.effects.clear();
        self.leftovers.clear();
    }

    /// Starts object `key`'s own clock at 0, standing in its idle: called
    /// as the caller lists it. Add it again when replacing it, even with
    /// an identical look. This ends any beams attached to the old object.
    pub fn add(&mut self, key: ObjectKey) {
        if self.objects.insert(key, Entry::default()).is_some() {
            self.effects.retain(|_, e| !e.anchor.beam_keys().contains(&key));
        }
    }

    /// Forgets object `key`, and the effects on it: taken out of the
    /// area, or drawn as the area view draws it from then on.
    pub fn forget(&mut self, key: ObjectKey) {
        self.objects.remove(&key);
        self.effects
            .retain(|(object, _), e| *object != Some(key) && !e.anchor.beam_keys().contains(&key));
    }

    pub(crate) fn insert_effect(
        &mut self,
        object: Option<ObjectKey>,
        key: EffectKey,
        mut e: Effect,
    ) {
        self.serial = self.serial.wrapping_add(1);
        e.serial = self.serial;
        self.effects.insert((object, key), e);
    }

    /// Whether a beam, projectile or location effect is pending or active.
    pub fn has_effect(&self, effect: EffectKey) -> bool {
        self.effects.contains_key(&(None, effect))
    }

    /// Immediately discards a beam, projectile or location effect, even
    /// before its first step. Returns whether it existed. No cessation,
    /// impact or end notice is produced.
    pub fn cancel_effect(&mut self, effect: EffectKey) -> bool {
        self.effects.remove(&(None, effect)).is_some()
    }

    /// Samples one attached effect's emitters at 30 Hz when enabled.
    /// The effect's models, hooks and lights still follow every
    /// [`AreaScene::step`](crate::AreaScene::step). Other applications,
    /// including a replacement with the same keys, keep their own settings.
    /// New applications use the ordinary frame interval.
    ///
    /// Call after [`AreaScene::apply_effect`](crate::AreaScene::apply_effect)
    /// and before stepping. As usual, give
    /// [`AreaScene::particles_live`](crate::AreaScene::particles_live) the
    /// same elapsed seconds and keep its simulations between calls. Extra
    /// camera draws with zero elapsed time consume no steps. A new view
    /// opened that way starts at the current sample, without prewarming.
    /// When the effect ends, a view with pending samples takes them on
    /// its next positive draw before letting the particles expire.
    ///
    /// A single long step samples up to the last eight seconds, using
    /// linear interpolation between known hook positions and the latest
    /// orientation. Between samples, particles in the model's space
    /// follow the current hook. A moving emitter's trail in world space
    /// can lag the hook until the next sample. A view that skips draws
    /// can only recover recent samples. Keep drawing each view for
    /// continuous playback.
    ///
    /// Returns false for an absent attachment or one already being
    /// removed. Repeating the same setting leaves the clock undisturbed.
    ///
    /// ```
    /// # use mg_area::{AreaModel, AreaScene, EffectDuration, EffectError, EffectKey, Live, ObjectKey};
    /// # fn attach(scene: &mut AreaScene, gpu: &mg_render::Gpu, game: &mg_rules::GameData,
    /// #     area: &AreaModel, live: &mut Live, host: ObjectKey, effect: EffectKey, row: u32)
    /// #     -> Result<(), EffectError> {
    /// scene.apply_effect(gpu, game, area, live, host, effect, row, EffectDuration::Lasting)?;
    /// assert!(live.set_effect_particle_step(host, effect, true));
    /// # Ok(()) }
    /// ```
    pub fn set_effect_particle_step(
        &mut self,
        object: ObjectKey,
        effect: EffectKey,
        enabled: bool,
    ) -> bool {
        let Some(e) = self.effects.get_mut(&(Some(object), effect)).filter(|e| !e.removed) else {
            return false;
        };
        for m in &mut e.models {
            if m.composed.emits() {
                m.particle_steps.set(enabled, &m.player);
            }
        }
        true
    }

    /// Removes effect `effect` from object `object`: each of its models
    /// that has a `cessation` plays it once and is gone, its particles
    /// living out by themselves ([`Live::leftovers`]); the others at once,
    /// their particles with them. [`Notice::EffectEnded`] tells when the
    /// last model is gone (at the next step, where none has one).
    /// To skip `cessation`, use [`Self::finish_effect`].
    pub fn remove_effect(&mut self, object: ObjectKey, effect: EffectKey) {
        self.remove((Some(object), effect));
    }

    /// Stops one object's effect without playing `cessation`. Its models
    /// and lights disappear immediately. Keep passing the same simulations
    /// to [`crate::AreaScene::particles_live`] so existing particles can
    /// expire at the last pose ([`mg_render::particles::Particles::stop`]).
    ///
    /// Returns false if the effect is absent or already being removed.
    /// Otherwise the row stays in [`Self::effects`] until the next step,
    /// which reports [`Notice::EffectEnded`] once unless the effect was
    /// replaced or forgotten first.
    pub fn finish_effect(&mut self, object: ObjectKey, effect: EffectKey) -> bool {
        let Some(e) = self.effects.get_mut(&(Some(object), effect)).filter(|e| !e.removed) else {
            return false;
        };
        e.removed = true;
        e.lamps.clear();
        for (n, mut m) in e.models.drain(..).enumerate() {
            m.leave_particles(&mut self.leftovers, e.serial, (Some(object), effect, n), 0.0);
        }
        true
    }

    /// Removes effect `effect` at a location, as [`Live::remove_effect`]
    /// removes one from an object. Beams and flights cancel immediately.
    pub fn remove_effect_at(&mut self, effect: EffectKey) {
        self.remove((None, effect));
    }

    fn remove(&mut self, key: (Option<ObjectKey>, EffectKey)) {
        let Some(e) = self.effects.get_mut(&key).filter(|e| !e.removed) else { return };
        if e.anchor.moving() {
            self.effects.remove(&key);
            return;
        }
        e.removed = true;
        for m in e.models.iter_mut().filter(|m| !m.gone) {
            if let Some(clip) = m.composed.animation(Some(vfx::CESSATION)) {
                m.player.play(Play::new(vfx::CESSATION, Mode::Once(Then::Hold)));
                m.particle_steps.change_to(&m.player, clip.length);
            } else {
                m.gone = true;
            }
        }
    }

    /// Applied visual effect rows, by object (`None` for a location or
    /// beam) and key. Projectiles have no visual effect row. Use
    /// [`Self::has_effect`] to check a projectile's key.
    pub fn effects(&self) -> impl Iterator<Item = (Option<ObjectKey>, EffectKey, u32)> + '_ {
        self.effects.iter().filter_map(|(&(o, k), e)| Some((o, k, e.row?)))
    }

    /// How many gone effect models' particles are living out.
    pub fn leftovers(&self) -> usize {
        self.leftovers.len()
    }

    /// How many models of the effect remain. A beam waiting for an
    /// endpoint or a flight awaiting launch counts as zero.
    pub fn effect_models(&self, object: Option<ObjectKey>, effect: EffectKey) -> usize {
        self.effects.get(&(object, effect)).map_or(0, |e| {
            e.models.iter().filter(|m| !m.gone && (!e.anchor.moving() || m.drawn.is_some())).count()
        })
    }

    /// What model `model` of effect `effect` on `object` plays, as its
    /// player has it.
    pub fn effect_player(
        &self,
        object: Option<ObjectKey>,
        effect: EffectKey,
        model: usize,
    ) -> Option<&Player> {
        Some(&self.effects.get(&(object, effect))?.models.get(model)?.player)
    }

    /// Whether object `key` was added.
    pub fn contains(&self, key: ObjectKey) -> bool {
        self.objects.contains_key(&key)
    }

    /// How many objects were added.
    pub fn len(&self) -> usize {
        self.objects.len()
    }

    /// Whether none was.
    pub fn is_empty(&self) -> bool {
        self.objects.is_empty()
    }

    /// The keys added, in order.
    pub fn keys(&self) -> impl Iterator<Item = ObjectKey> + '_ {
        self.objects.keys().copied()
    }

    fn entry(&mut self, key: ObjectKey) -> &mut Player {
        &mut self.objects.entry(key).or_default().player
    }

    /// Plays `play` on object `key` from its start, in place of what plays
    /// and of what was queued, blended from the pose drawn over its
    /// `transtime` ([`Player::play`]). The name is the stock one: the
    /// object's `AnimationReplace` is applied as it is played, and a
    /// creature model's `c` name stands in for one it lacks (`crun` for
    /// `run`: [`mg_preview::compose::Composed::play_name`]). An object not
    /// added is added first.
    pub fn play(&mut self, key: ObjectKey, play: Play) {
        self.entry(key).play(play);
    }

    /// Plays `play` on object `key` after what plays ([`Player::queue`]).
    pub fn queue(&mut self, key: ObjectKey, play: Play) {
        self.entry(key).queue(play);
    }

    /// Object `key` back to its idle, blended over its `transtime`
    /// ([`Player::stop`]).
    pub fn stop(&mut self, key: ObjectKey) {
        self.entry(key).stop();
    }

    /// Stop this object and limit its blend into idle to `max_seconds`
    /// of elapsed time. A shorter idle transition stays shorter. The limit
    /// applies only to this stop (see [`Player::stop_with_blend_cap`]).
    ///
    /// ```
    /// use mg_area::{Live, ObjectKey};
    /// use mg_preview::play::{Mode, Play};
    ///
    /// let mut live = Live::default();
    /// let actor = ObjectKey(7);
    /// live.play(actor, Play::new("walk", Mode::Loop));
    /// // Between steps, reverse the loop without changing the current pose.
    /// live.set_speed(actor, -1.25);
    /// // Later, allow at most an eighth of a second to blend into idle.
    /// live.stop_with_blend_cap(actor, 0.125);
    /// assert!(live.playing(actor).is_none());
    /// ```
    pub fn stop_with_blend_cap(&mut self, key: ObjectKey, max_seconds: f32) {
        self.entry(key).stop_with_blend_cap(max_seconds);
    }

    /// The speed of what object `key` plays now ([`Player::set_speed`]).
    /// A negative speed reverses a loop in place, including the idle.
    pub fn set_speed(&mut self, key: ObjectKey, speed: f32) {
        self.entry(key).set_speed(speed);
    }

    /// Holds object `key` still, or lets it go on ([`Player::pause`]).
    pub fn pause(&mut self, key: ObjectKey, paused: bool) {
        self.entry(key).pause(paused);
    }

    /// What object `key` plays from its start again ([`Player::restart`]).
    pub fn restart(&mut self, key: ObjectKey) {
        self.entry(key).restart();
    }

    /// Object `key`'s player: what it plays, the time in it, what is
    /// queued.
    pub fn player(&self, key: ObjectKey) -> Option<&Player> {
        self.objects.get(&key).map(|e| &e.player)
    }

    /// The animation object `key` plays and the time in it (as asked:
    /// [`Play::animation`]); `None` while its idle plays, or it was not
    /// added.
    pub fn playing(&self, key: ObjectKey) -> Option<(&str, f32)> {
        self.player(key)?.now()
    }

    /// What object `key` plays as it was asked ([`Player::current`]):
    /// `None` while its idle plays, or it was not added.
    pub fn current(&self, key: ObjectKey) -> Option<&Play> {
        self.player(key)?.current()
    }

    /// How object `key`'s dangly meshes swing as the last step left them
    /// (hair, capes, a robe's panels, tails: [`Composed::swing`]; the area
    /// view, drawn without [`Live`], swings none):
    /// `None` for one not added.
    pub fn swing(&self, key: ObjectKey) -> Option<&Swing> {
        self.objects.get(&key).map(|e| &e.swing)
    }

    /// The pose object `key` was drawn in at the last step, if it was of
    /// the look at `look`.
    pub(crate) fn drawn(&self, key: ObjectKey, look: usize) -> Option<&Drawn> {
        self.objects.get(&key)?.drawn.as_ref().filter(|d| d.look == look)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn play_adds_and_forget_takes_out() {
        let mut live = Live::default();
        assert!(live.is_empty());
        live.play(ObjectKey(3), Play::new("walk", Mode::Loop));
        live.add(ObjectKey(1));
        assert_eq!(live.keys().collect::<Vec<_>>(), [ObjectKey(1), ObjectKey(3)]);
        assert_eq!(live.playing(ObjectKey(3)), Some(("walk", 0.0)));
        assert_eq!(live.current(ObjectKey(3)).map(|p| &p.mode), Some(&Mode::Loop));
        assert_eq!(live.playing(ObjectKey(1)), None);
        live.queue(ObjectKey(3), Play::new("run", Mode::Once(Then::Idle)));
        assert_eq!(live.player(ObjectKey(3)).unwrap().queued().count(), 1);
        live.stop(ObjectKey(3));
        assert_eq!(live.playing(ObjectKey(3)), None);
        live.forget(ObjectKey(3));
        assert!(!live.contains(ObjectKey(3)));
        assert_eq!(live.len(), 1);
    }

    #[test]
    fn a_notice_is_of_its_object() {
        let n = Notice::of(ObjectKey(9), Heard::Ended { animation: "open".into() });
        assert_eq!(n, Notice::Ended { object: ObjectKey(9), animation: "open".into() });
        assert_eq!(n.object(), Some(ObjectKey(9)));
        let at = Notice::EffectEnded { object: None, effect: EffectKey(1) };
        assert_eq!(at.object(), None);
    }
}
