//! Visual effects in the area, for a game client: applied by the caller's
//! keys ([`AreaScene::apply_effect`], [`AreaScene::apply_effect_at`],
//! [`AreaScene::apply_beam`], [`AreaScene::apply_projectile`]),
//! held in its [`Live`], stepped with the objects ([`AreaScene::step`])
//! and drawn with them ([`AreaScene::scene_live`],
//! [`AreaScene::particles_live`]). What a row shows and how its models
//! play is `mg_preview::vfx`'s.

use std::collections::HashMap;
use std::sync::{Arc, Weak};

use glam::{Mat4, Vec3};
use mg_preview::compose::Composed;
use mg_preview::play::Player;
use mg_preview::vfx::{self, Applied, Hook, Target};
use mg_preview::{CREATURE_LIGHT_NODE, CREATURE_LIGHT_OFFSET, EffectLight, Preview};
use mg_render::scene::{Instance, PointLight};
use mg_render::{Gpu, particles};
use mg_rules::GameData;

use super::{AreaScene, Models, SimKey, View};
use crate::live::{
    Effect, EffectDrawn, EffectDuration, EffectKey, EffectModel, FIRED_HOLD, LEFTOVER_LONGEST,
    Leftover, Live, Notice, ObjectKey, STILL_STAND,
};
use crate::{AreaModel, ObjectKind};

mod motion;
mod sampling;
pub(crate) use motion::Anchor;
use motion::Position;
pub use motion::Projectile;
pub(crate) use sampling::ParticleSteps;

/// Why an effect was not applied.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum EffectError {
    /// `visualeffects.2da` has no such row (or one of no label).
    #[error("visualeffects.2da has no row {0}")]
    NoRow(u32),
    /// No object of the area has the key, or it is drawn as no model.
    #[error("no object of key {0:?} drawn in the area")]
    NoObject(ObjectKey),
    #[error("visualeffects.2da row {0} has no beam model")]
    NoBeam(u32),
    #[error("spells.2da row {0} has no projectile model")]
    NoProjectile(u32),
    #[error("cannot load effect model {0}")]
    NoModel(String),
    #[error("expected a finite affine transform or finite flight path")]
    InvalidTransform,
    #[error("flight duration must be finite and positive")]
    InvalidDuration,
}

/// An affine inverse can round its bottom right entry by a few ulps.
/// Restore the exact affine row before composing with a world transform.
fn affine_transform(mut at: Mat4) -> Result<Mat4, EffectError> {
    if !at.is_finite() || !at.row(3).abs_diff_eq(glam::Vec4::W, 1e-6) {
        return Err(EffectError::InvalidTransform);
    }
    at.x_axis.w = 0.;
    at.y_axis.w = 0.;
    at.z_axis.w = 0.;
    at.w_axis.w = 1.;
    Ok(at)
}

/// What an effect on an object of `kind` hangs on.
fn target(kind: ObjectKind) -> Target {
    match kind {
        ObjectKind::Creature => Target::Creature,
        ObjectKind::Door => Target::Door,
        _ => Target::Placeable,
    }
}

/// Where a model hangs at `hook` of an object at `transform`: turned with
/// the hook (`follow`), else where the hook is, turned as the object is.
fn hung(transform: Mat4, hook: Mat4, follow: bool) -> Mat4 {
    if follow {
        return hook;
    }
    let (_, turn, _) = transform.to_scale_rotation_translation();
    Mat4::from_rotation_translation(turn, hook.w_axis.truncate())
}

/// The instances of `models` at rest where each is put, as `view` shows an
/// effect's: models added to the area's, with no light, animation or
/// particles ([`AreaScene::placed_model`]).
pub fn placed_models(view: &View, models: &[(Arc<Composed>, Mat4)]) -> Vec<Instance> {
    let rest = models.iter().flat_map(|(c, at)| c.instances(None, 0.0, *at));
    rest.map(|i| Instance {
        casts_shadows: view.creature_shadows && i.casts_shadows,
        casts_light_shadows: false,
        ..i
    })
    .collect()
}

impl AreaScene {
    /// Applies `visualeffects.2da` row `row` to the object of key
    /// `object` as effect `effect` (in place of one of the same key on
    /// it): its models hung on the object's hooks (head, impact, and the
    /// ground's by the object's size: a creature's `SIZECATEGORY`,
    /// [`vfx::OBJECT_SIZE`] for the others, [`mg_preview::Preview::size`]),
    /// each playing its `impact` then its `duration` ([`vfx::sequence`]),
    /// and a lighting effect's light (`progfx.2da` type 4, at a creature's
    /// `headconjure` as a held light is; at another object's origin). A
    /// model whose hook the object lacks is not drawn ([`vfx::hook_node`]).
    /// Applied as `duration`: a fired effect (`EffectDuration::Instant`,
    /// or an `F` or `P` row however applied) plays each model's `impact`
    /// and is gone once its models have stood their while after it (3 s),
    /// a model with no `impact` standing still 4 s, its `duration` not
    /// played, as the client's do ([`Notice::EffectEnded`]); any other
    /// lasts until [`Live::remove_effect`] or [`Live::finish_effect`].
    /// Returns the names of models that could not be loaded. The effect
    /// uses the others. Use [`Live::set_effect_particle_step`] after applying
    /// to sample this attachment's emitters at 30 Hz.
    #[allow(clippy::too_many_arguments)]
    pub fn apply_effect(
        &mut self,
        gpu: &Gpu,
        game: &GameData,
        area: &AreaModel,
        live: &mut Live,
        object: ObjectKey,
        effect: EffectKey,
        row: u32,
        duration: EffectDuration,
    ) -> Result<Vec<String>, EffectError> {
        let fx = vfx::row(game, row).ok_or(EffectError::NoRow(row))?;
        let applied = Applied::on_object(fx.kind, duration == EffectDuration::Instant);
        let i = area
            .position_of(object)
            .filter(|&i| self.objects.get(i).is_some_and(Option::is_some))
            .ok_or(EffectError::NoObject(object))?;
        let o = &area.objects[i];
        let host = self.objects[i].clone().expect("drawn");
        let creature = o.kind == ObjectKind::Creature;
        let size = o.preview.as_ref().and_then(|p| p.size).filter(|_| creature);
        let models = self.models(game);
        let load = |n: &str| models.load(n);
        let size = size.unwrap_or(vfx::OBJECT_SIZE);
        let (made, missing) = self.effect_models(gpu, &models, fx.models(size));
        let base = &host.composed.base().model;
        let target = target(o.kind);
        // (A model whose hook the object lacks is not drawn.)
        let made = made
            .into_iter()
            .filter_map(|(hook, composed)| {
                Some((hook, composed, vfx::hook_node(base, target, hook)?))
            })
            .collect();
        // (A lighting effect's light: where a held item's is on a creature.)
        let lamps = vfx::light(game, &fx).map_or_else(Vec::new, |(model, animation, shadows)| {
            let (attach, offset) = if creature {
                (Some(CREATURE_LIGHT_NODE.to_string()), CREATURE_LIGHT_OFFSET)
            } else {
                (None, Vec3::ZERO)
            };
            let light = EffectLight { model, animation, shadows, attach, offset };
            host.composed.effect_lamps(&[light], &load)
        });
        self.keep(models);
        live.insert_effect(
            Some(object),
            effect,
            started(&fx, made, lamps, Anchor::Object, applied),
        );
        Ok(missing)
    }

    /// Applies `visualeffects.2da` row `row` at a location (`at`: where it
    /// stands and how it is turned) as effect `effect`, fired as the game
    /// fires an effect at a location whatever its duration: one model of
    /// the row at `at`, the head's, else the impact's, else the ground's
    /// of a medium target ([`vfx::VisualEffect::model_at_location`]), with
    /// an `impact` playing it once ([`vfx::sequence`]), standing held at
    /// its end 3 s and then gone with its particles, as the client's do; a
    /// duration row's model with none stays until
    /// [`Live::remove_effect_at`]. A lighting effect gives no light there.
    /// Use a finite affine transform in world meters. This can show an
    /// impact independently of any [`Self::apply_projectile`] flight.
    pub fn apply_effect_at(
        &mut self,
        gpu: &Gpu,
        game: &GameData,
        live: &mut Live,
        effect: EffectKey,
        row: u32,
        at: Mat4,
    ) -> Result<Vec<String>, EffectError> {
        let at = affine_transform(at)?;
        let fx = vfx::row(game, row).ok_or(EffectError::NoRow(row))?;
        let models = self.models(game);
        let one = fx.model_at_location().into_iter().collect();
        let (made, missing) = self.effect_models(gpu, &models, one);
        self.keep(models);
        let made = made.into_iter().map(|(hook, c)| (hook, c, None)).collect();
        let started = started(&fx, made, Vec::new(), Anchor::Location(at), Applied::AtLocation);
        live.insert_effect(None, effect, started);
        Ok(missing)
    }

    /// The models `named` of an effect, each with its hook, loaded once
    /// while some effect has them; and the names of those that could not
    /// be.
    fn effect_models(
        &mut self,
        gpu: &Gpu,
        models: &Models<'_>,
        named: Vec<(Hook, &str)>,
    ) -> (Vec<(Hook, Arc<Composed>)>, Vec<String>) {
        let (mut made, mut missing) = (Vec::new(), Vec::new());
        self.effect_cache.retain(|_, c| c.strong_count() > 0);
        for (hook, name) in named {
            let kept = self.effect_cache.get(name).and_then(Weak::upgrade);
            let composed = kept.or_else(|| {
                let c = Arc::new(Composed::new(gpu, &Preview::model(name), &|n| models.load(n))?);
                self.effect_cache.insert(name.to_string(), Arc::downgrade(&c));
                Some(c)
            });
            match composed {
                Some(c) => made.push((hook, c)),
                None => missing.push(name.to_string()),
            }
        }
        (made, missing)
    }

    /// The model `name` (not the area's: one a plugin's layer puts down),
    /// loaded as an effect's is and shared with them; kept while the
    /// caller keeps it, read anew (and looked for anew) otherwise. `None`
    /// where it isn't found, can't be read or breaks what builds it.
    pub fn placed_model(
        &mut self,
        gpu: &Gpu,
        game: &GameData,
        name: &str,
    ) -> Option<Arc<Composed>> {
        let name = name.to_ascii_lowercase();
        let had = self.parsed.contains_key(&name);
        let models = self.models(game);
        let made = mg_render::guard::guarded(&name, || {
            self.effect_models(gpu, &models, vec![(Hook::Root, &name)]).0.pop()
        });
        self.keep(models);
        if !had {
            self.parsed.remove(&name);
        }
        made.flatten().map(|(_, c)| c)
    }

    /// Where a model of `effect` on `hook` hangs on the area's object `i`,
    /// as it stands at rest: [`AreaScene::apply_effect`]'s place. `None`
    /// where the object is drawn as no model or lacks the hook.
    pub fn placed_hook(
        &self,
        area: &AreaModel,
        i: usize,
        effect: &vfx::VisualEffect,
        hook: Hook,
    ) -> Option<Mat4> {
        let (o, shown) = (area.objects.get(i)?, self.objects.get(i)?.as_ref()?);
        let base = shown.composed.base();
        let transform = o.model_transform();
        let node = vfx::hook_node(&base.model, target(o.kind), hook)?;
        let node = node.and_then(|n| base.rest.get(n).copied()).unwrap_or(Mat4::IDENTITY);
        Some(hung(transform, transform * node, effect.follows(hook)))
    }

    /// Moves the effects in `live` on by `dt` (their own players: each
    /// model's sequence), takes out those that have ended (pushing
    /// [`Notice::EffectEnded`]) and puts each model where its object's
    /// hook is as the object stands after this step. Gives how many models
    /// it posed.
    pub(super) fn step_effects(
        &self,
        area: &AreaModel,
        at: &HashMap<ObjectKey, usize>,
        live: &mut Live,
        dt: f32,
        notices: &mut Vec<Notice>,
    ) -> usize {
        let mut heard = Vec::new();
        let mut posed = 0;
        let Live { objects, effects, leftovers, .. } = live;
        let dt = if dt.is_finite() { dt.max(0.0) } else { 0.0 };
        // (Gone models' particles: let go once lived out, or after the
        // longest.)
        leftovers.retain_mut(|l| {
            l.age += dt;
            !l.simulations.is_empty() && l.age <= LEFTOVER_LONGEST
        });
        effects.retain(|&(object, key), e| {
            // Time before launch belongs to neither the flight nor its
            // animation and emitters. A pending beam also starts fresh.
            let first = e.anchor.moving() && e.models.first().is_some_and(|m| m.drawn.is_none());
            let dt = if first { 0.0 } else { dt };
            let fixed = match e.anchor.step(self, area, at, objects, dt) {
                Position::Pending => return true,
                Position::Ended => {
                    notices.push(Notice::EffectEnded { object, effect: key });
                    return false;
                }
                Position::Draw(world) => world,
            };
            // (Removed without a `cessation`: gone at once, its particles
            // with it.)
            for m in e.models.iter_mut().filter(|m| m.gone) {
                m.drawn = None;
            }
            // (Its object, as this step left it: the transform, and the
            // nodes the hooks are.)
            let host = object.and_then(|k| {
                let i = *at.get(&k)?;
                let shown = self.objects.get(i)?.as_ref()?;
                let drawn = objects.get(&k).and_then(|en| en.drawn.as_ref());
                let pose = drawn.filter(|d| d.look == Arc::as_ptr(shown) as usize);
                Some((area.objects[i].model_transform(), shown, pose.map(|d| &d.pose)))
            });
            for (n, m) in e.models.iter_mut().enumerate().filter(|(_, m)| !m.gone) {
                let c = m.composed.clone();
                let before = m.player.time();
                m.player.step(dt, &|n| c.animation(n), &mut heard);
                heard.clear();
                let over = m.player.held() || (m.player.current().is_none() && !e.lasting);
                if over && !e.removed {
                    // (Fired, it stands a while held at its impact's last
                    // frame, its emitters going on; or still, where it
                    // plays nothing.)
                    let stands = if m.player.held() { FIRED_HOLD } else { m.still };
                    if m.held >= stands {
                        m.gone = true;
                        m.drawn = None;
                        continue;
                    }
                    m.held += dt;
                }
                let world = match (fixed, &host) {
                    (Some(at), _) => Some(at),
                    (None, Some((transform, shown, pose))) => {
                        let rest = &shown.composed.base().rest;
                        let node = m.node.and_then(|n| match pose {
                            Some(p) => p.base().get(n).copied(),
                            None => rest.get(n).copied(),
                        });
                        let hook = *transform * node.unwrap_or(Mat4::IDENTITY);
                        Some(hung(*transform, hook, m.follow))
                    }
                    (None, None) => None,
                };
                if over && e.removed {
                    // Cessation plays once at speed one. Only the part
                    // of the step before its end can still make particles.
                    let active = (m.player.time() - before).clamp(0.0, dt);
                    let age = m.particle_steps.finish(&c, dt, active, m.drawn.as_mut(), world);
                    m.gone = true;
                    m.leave_particles(leftovers, e.serial, (object, key, n), age);
                    continue;
                }
                m.particle_steps.step(&c, dt, m.drawn.as_ref(), world, &m.player);
                m.drawn = world.map(|world| {
                    posed += 1;
                    let animation = m.player.animation().map(str::to_string);
                    let time = m.player.time();
                    let pose = c.sample(animation.as_deref(), time);
                    // (Swung by its own animation, as the client swings
                    // one: not by its object's moving.)
                    c.swing(&mut m.swing, &pose, dt, Vec3::ZERO);
                    EffectDrawn { world, pose, animation, time, first }
                });
            }
            let ended = e.models.iter().all(|m| m.gone) && (e.removed || !e.lasting);
            if ended {
                notices.push(Notice::EffectEnded { object, effect: key });
            }
            !ended
        });
        posed
    }

    /// The effects' models in `live` as the last step posed them, and
    /// their lights where `view` is lit: those on an object `view` shows,
    /// and those at a location. They cast the sun's shadows where what
    /// moves does (creature shadows), each mesh by its own `shadow` flag,
    /// as the client draws an effect's model (`docs/findings.md`, "Effect
    /// models cast the sun's shadows").
    pub(super) fn effect_instances(
        &self,
        area: &AreaModel,
        view: &View,
        live: &Live,
        instances: &mut Vec<Instance>,
        lights: &mut Vec<PointLight>,
    ) {
        for (&(object, _), e) in &live.effects {
            let host = object.and_then(|k| area.objects.iter().find(|o| o.key == Some(k)));
            if host.is_some_and(|o| !view.shows(o.kind)) || (object.is_some() && host.is_none()) {
                continue;
            }
            for m in &e.models {
                let Some(d) = m.drawn.as_ref().filter(|_| !m.gone) else { continue };
                let c = &m.composed;
                let a = d.animation.as_deref();
                let drawn = c.instances_swung(&d.pose, &m.swing, a, d.time, d.world);
                instances.extend(drawn.into_iter().map(|i| Instance {
                    casts_shadows: view.creature_shadows && i.casts_shadows,
                    casts_light_shadows: false,
                    ..i
                }));
                if view.lit {
                    lights.extend(c.point_lights_at(a, d.time, d.world));
                }
            }
            if let (true, Some(o)) = (view.lit, host) {
                let transform = o.model_transform();
                lights.extend(e.lamps.iter().filter_map(|l| l.placed(transform, &|_| None)));
            }
        }
    }

    /// The effects' particles in `live`, kept in `sims` by their objects'
    /// and their own keys ([`SimKey`]): a new simulation starts as the
    /// effect does, with nothing run ahead (an impact's burst is seen), and
    /// one that is gone is let go with its model. Their keys go in `seen`.
    pub(super) fn effect_particles(
        &self,
        live: &Live,
        sims: &mut std::collections::HashMap<SimKey, particles::Particles>,
        dt: f32,
        camera: Mat4,
        seen: &mut std::collections::HashSet<SimKey>,
        out: &mut Vec<particles::ParticleBatch>,
    ) {
        for (&(object, effect), e) in &live.effects {
            for (n, m) in e.models.iter().enumerate() {
                let Some(d) = m.drawn.as_ref().filter(|_| !m.gone) else { continue };
                let c = &m.composed;
                if !c.emits() {
                    continue;
                }
                let name = c.base().model.name.clone();
                let drawn = mg_render::guard::guarded(&name, || {
                    let mut batches = Vec::new();
                    let mut keys = Vec::new();
                    let clock = m.particle_steps.clock();
                    let (animation, time) =
                        clock.map_or((d.animation.as_deref(), d.time), |s| s.current());
                    for em in c.emitting(animation, time) {
                        let key =
                            SimKey::of_effect(object, effect, e.serial, n, em.source, em.model);
                        let sim = sims.entry(key).or_insert_with(|| {
                            let mut sim = m.simulations.seeded(em.model, key.seed());
                            if let Some(clock) = clock {
                                clock.start(&mut sim, c, em.source, d.world, dt);
                            }
                            sim
                        });
                        keys.push(key);
                        if let Some(clock) = clock {
                            batches.extend(clock.draw(sim, c, em, d.world, dt, camera));
                            continue;
                        }
                        let at = d.world * em.transform;
                        let t = em.held_at.unwrap_or(d.time);
                        sim.ground = d.world.w_axis.z;
                        let dt = if d.first { 0.0 } else { dt };
                        sim.update_with_beam(
                            em.model,
                            em.animation,
                            t,
                            dt,
                            &em.pose,
                            at,
                            e.anchor.ends(),
                        );
                        batches.extend(sim.batches(
                            em.model,
                            em.animation,
                            t,
                            &em.pose,
                            at,
                            camera,
                        ));
                    }
                    (batches, keys)
                });
                if let Some((batches, keys)) = drawn {
                    seen.extend(keys);
                    out.extend(batches);
                }
            }
        }
        // A finished model's simulations take their final samples under
        // keys of their own, then stop and let the survivors live out.
        for l in &live.leftovers {
            let c = &l.composed;
            let (object, effect, n) = l.from;
            for em in c.emitting(l.animation.as_deref(), l.time) {
                let key = SimKey::of_leftover(l.serial, n, em.source, em.model);
                let owned = SimKey::of_effect(object, effect, l.serial, n, em.source, em.model);
                if let Some(sim) = sims.remove(&owned) {
                    sims.insert(key, sim);
                }
                let Some(sim) = sims.get_mut(&key) else { continue };
                let at = l.world * em.transform;
                let t = em.held_at.unwrap_or(l.time);
                if let Some(clock) = l.particle_steps.clock() {
                    let advancing = dt.is_finite() && dt > 0.0;
                    let takeover = !sim.stopped();
                    if takeover {
                        if !advancing && clock.pending(sim) {
                            // Keep even an empty simulation. Its first
                            // births may be in the pending interval.
                            out.extend(clock.draw(sim, c, em, l.world, dt, camera));
                            seen.insert(key);
                            continue;
                        }
                        clock.drain(sim, c, &em);
                        sim.stop();
                    }
                    if advancing {
                        // A camera-only stop still has a sample number.
                        // The first update after stopping consumes it.
                        let elapsed = if takeover || sim.last_sample().is_some() {
                            clock.remainder() + l.age
                        } else {
                            dt
                        };
                        // Particles::advance takes at most a quarter second.
                        let mut left = elapsed.min(LEFTOVER_LONGEST);
                        while left > 0.25 && sim.live() {
                            sim.update(em.model, em.animation, t, 0.25, &em.pose, at);
                            left -= 0.25;
                        }
                        sim.update(em.model, em.animation, t, left, &em.pose, at);
                    }
                } else {
                    if !sim.stopped() {
                        sim.stop();
                    }
                    sim.update(em.model, em.animation, t, dt, &em.pose, at);
                }
                if sim.live() {
                    out.extend(sim.batches(em.model, em.animation, t, &em.pose, at, camera));
                    seen.insert(key);
                }
            }
        }
    }
}

/// An effect of row `fx` started, applied as `applied`: each of its
/// models (with its hook and the node that is, its player at its
/// sequence's start) and its light.
fn started(
    fx: &vfx::VisualEffect,
    made: Vec<(Hook, Arc<Composed>, Option<usize>)>,
    lamps: Vec<mg_render::anim::Lamp>,
    anchor: Anchor,
    applied: Applied,
) -> Effect {
    let mut lasting = applied == Applied::Kept;
    let models = made
        .into_iter()
        .map(|(hook, composed, node)| {
            let mut player = Player::new();
            let c = composed.clone();
            let has = |n: &str| c.animation(Some(n)).is_some();
            lasting |= vfx::lasts(&has, fx.kind, applied);
            let sequence = vfx::sequence(&has, fx.kind, applied);
            // (Fired on an object with nothing to play: it stands still.)
            let still =
                if applied == Applied::Instant && sequence.is_empty() { STILL_STAND } else { 0.0 };
            let mut sequence = sequence.into_iter();
            if let Some(first) = sequence.next() {
                player.play(first);
            }
            sequence.for_each(|p| player.queue(p));
            let follow = fx.follows(hook);
            EffectModel::new(composed, node, follow, player, still)
        })
        .collect();
    Effect { serial: 0, row: Some(fx.row), lasting, models, lamps, anchor, removed: false }
}

impl EffectModel {
    /// Let this model's particles finish at its last pose. The serial
    /// keeps them separate from a new effect that reuses the same key.
    pub(crate) fn leave_particles(
        &mut self,
        leftovers: &mut Vec<Leftover>,
        serial: u64,
        from: (Option<ObjectKey>, EffectKey, usize),
        age: f32,
    ) {
        let Some(d) = self.drawn.take() else { return };
        if !self.composed.emits() || age > LEFTOVER_LONGEST {
            return;
        }
        // The hook follows every step. The last particle sample can be
        // slightly earlier in the clip, or just before a clip change.
        let (animation, time) = match self.particle_steps.clock() {
            Some(clock) => {
                let (animation, time) = clock.current();
                (animation.map(str::to_owned), time)
            }
            None => (d.animation, d.time),
        };
        leftovers.push(Leftover {
            serial,
            from,
            composed: self.composed.clone(),
            world: d.world,
            animation,
            time,
            particle_steps: std::mem::take(&mut self.particle_steps),
            age,
            simulations: std::mem::take(&mut self.simulations),
        });
    }

    fn new(
        composed: Arc<Composed>,
        node: Option<usize>,
        follow: bool,
        player: Player,
        still: f32,
    ) -> Self {
        Self {
            composed,
            node,
            follow,
            player,
            particle_steps: ParticleSteps::default(),
            simulations: particles::SimulationGroup::default(),
            gone: false,
            held: 0.0,
            still,
            drawn: None,
            swing: Default::default(),
        }
    }
}
