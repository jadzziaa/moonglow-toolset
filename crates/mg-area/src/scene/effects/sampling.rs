//! A second player for the emitters of one attached model. Advancing it
//! in identical steps matters even on a stationary host. Accumulating
//! animation time in smaller increments can put a loop on the other side
//! of a key. The ordinary player still poses the model at every step.

use std::collections::VecDeque;
use std::sync::Arc;

use glam::Mat4;
use mg_preview::compose::{Composed, Emitting};
use mg_preview::play::Player;
use mg_render::particles::{ParticleBatch, Particles};

use super::EffectDrawn;

const HZ: f64 = 30.0;
const STEP: f32 = 1.0 / HZ as f32;
const MAX_STEPS: usize = 240;
const RECENT: usize = 8;

/// Keep the numbers distinct across changes of mode, even if there
/// wasn't a draw in between. A new application has new simulations.
#[derive(Debug, Default)]
pub(crate) struct ParticleSteps {
    next: u64,
    clock: Option<Box<Clock>>,
}

#[derive(Debug)]
pub(super) struct Clock {
    player: Player,
    fraction: f64,
    /// Part of the next tick that elapsed before a manual clip change.
    before_change: f64,
    /// Whole samples left strictly before the end of a cessation.
    remaining: Option<f64>,
    through: u64,
    /// A new simulation starts here, without replaying earlier frames.
    start: usize,
    /// Playback coordinates and hook placements, never full node poses.
    samples: VecDeque<Sample>,
}

#[derive(Debug)]
struct Sample {
    animation: Option<Arc<str>>,
    time: f32,
    world: Mat4,
}

impl ParticleSteps {
    pub(crate) fn set(&mut self, enabled: bool, player: &Player) {
        if enabled == self.clock.is_some() {
            return;
        }
        if let Some(old) = self.clock.take() {
            self.next = old.through.wrapping_add(1);
        } else {
            self.clock = Some(Box::new(Clock {
                player: player.clone(),
                fraction: 0.0,
                before_change: 0.0,
                remaining: None,
                through: self.next,
                start: 0,
                samples: VecDeque::new(),
            }));
        }
    }

    /// A caller-requested cessation starts now. Queued clips and loops
    /// are already handled by the fixed player's own sequence.
    pub(crate) fn change_to(&mut self, player: &Player, length: f32) {
        if let Some(clock) = &mut self.clock {
            clock.player = player.clone();
            clock.before_change = clock.fraction;
            clock.remaining = Some(before_end(length, clock.fraction));
        }
    }

    pub(super) fn clock(&self) -> Option<&Clock> {
        self.clock.as_deref()
    }

    pub(super) fn step(
        &mut self,
        c: &Composed,
        dt: f32,
        previous: Option<&EffectDrawn>,
        world: Option<Mat4>,
        live: &Player,
    ) {
        let Some(clock) = &mut self.clock else { return };
        let Some(world) = world else {
            // There is no hook to sample. Rejoin at the live time, which
            // includes any partial tick and any intervening clip change.
            clock.samples.clear();
            clock.start = 0;
            clock.player.clone_from(live);
            clock.fraction = 0.0;
            clock.before_change = 0.0;
            if clock.remaining.is_some() {
                let left = c.animation(live.animation()).map_or(0.0, |a| a.length - live.time());
                clock.remaining = Some(before_end(left, 0.0));
            }
            return;
        };
        clock.step(c, dt, previous.map_or(world, |d| d.world), world);
    }

    /// The last frame may extend past the cessation. Stop the hook and
    /// emission at the end of the clip, and return the time since then.
    pub(super) fn finish(
        &mut self,
        c: &Composed,
        dt: f32,
        active: f32,
        previous: Option<&mut EffectDrawn>,
        world: Option<Mat4>,
    ) -> f32 {
        let (Some(clock), Some(previous)) = (&mut self.clock, previous) else { return 0.0 };
        // If the host has disappeared, keep the last pose and let the
        // existing particles age without inventing new hook positions.
        let Some(mut end) = world else { return dt };
        let from = previous.world;
        if active < dt {
            end.w_axis = from.w_axis + (end.w_axis - from.w_axis) * (active / dt);
        }
        clock.step(c, active, from, end);
        previous.world = end;
        dt - active
    }
}

/// Set the limit once, before rounding in the live player's small steps
/// can postpone its end notice by a frame. Compare in the clip's own
/// precision so an end exactly on a tick excludes it.
fn before_end(length: f32, fraction: f64) -> f64 {
    let n = (f64::from(length.max(0.0)) * HZ + fraction).floor();
    if n > 0.0 && ((n - fraction) / HZ) as f32 >= length { n - 1.0 } else { n }
}

impl Clock {
    fn step(&mut self, c: &Composed, dt: f32, from: Mat4, world: Mat4) {
        if self.samples.is_empty() {
            self.record(from);
        }
        if dt == 0.0 {
            return;
        }
        // Keep a few boundaries for a view drawn less often, plus all
        // of this step. Each simulator reads them with its own cursor.
        while self.samples.len() > RECENT {
            self.samples.pop_front();
        }
        self.start = self.samples.len() - 1;
        let ticks = self.fraction + f64::from(dt) * HZ;
        // A sum of f32 substeps can land a few ulps short of a tick.
        // Snap only at whole boundaries, without losing tiny steps.
        let nearest = ticks.round();
        let ticks = if nearest >= 1.0 && (nearest - ticks).abs() <= (2.0e-7 * nearest).max(1.0e-5) {
            nearest
        } else {
            ticks
        };
        // At the end itself the model is gone. If it ends on a boundary
        // that last tick belongs entirely to the surviving particles.
        let mut whole = ticks.floor();
        if let Some(remaining) = &mut self.remaining {
            whole = whole.min(*remaining);
            *remaining -= whole;
        }
        self.fraction = ticks - whole;
        let count = (whole as usize).min(MAX_STEPS);
        let find = |n: Option<&str>| c.animation(n);
        let mut heard = Vec::new();
        if whole > MAX_STEPS as f64 {
            // Skip excess time in one lookup, then sample the recent
            // motion. Never loop or allocate in proportion to a stall.
            let skip = (whole - MAX_STEPS as f64 - self.before_change) / HZ;
            self.before_change = 0.0;
            self.player.step(skip as f32, &find, &mut heard);
            heard.clear();
        }
        for left in (0..count).rev() {
            let elapsed = (1.0 - std::mem::take(&mut self.before_change)) / HZ;
            self.player.step(elapsed as f32, &find, &mut heard);
            heard.clear();
            let ago = (left as f64 + self.fraction) / HZ;
            let weight = (ago / f64::from(dt)).clamp(0.0, 1.0) as f32;
            let mut at = world;
            at.w_axis += (from.w_axis - world.w_axis) * weight;
            self.through = self.through.wrapping_add(1);
            self.record(at);
        }
    }

    fn record(&mut self, world: Mat4) {
        let name = self.player.animation();
        let animation = match self.samples.back() {
            Some(last) if last.animation.as_deref() == name => last.animation.clone(),
            _ => name.map(Arc::from),
        };
        self.samples.push_back(Sample { animation, time: self.player.time(), world });
    }

    pub(super) fn current(&self) -> (Option<&str>, f32) {
        self.samples.back().map_or((self.player.animation(), self.player.time()), |s| {
            (s.animation.as_deref(), s.time)
        })
    }

    /// A new view starts at the beginning of the interval it advances,
    /// or at the current sample when it opens on a paused picture.
    pub(super) fn start(
        &self,
        sim: &mut Particles,
        c: &Composed,
        source: usize,
        world: Mat4,
        dt: f32,
    ) {
        let start = if dt.is_finite() && dt > 0.0 {
            self.start
        } else {
            self.samples.len().saturating_sub(1)
        };
        let (animation, time, world) = match self.samples.get(start) {
            Some(s) => (s.animation.as_deref(), s.time, s.world),
            None => (self.player.animation(), self.player.time(), world),
        };
        let first = self.through - self.samples.len().saturating_sub(start + 1) as u64;
        if let Some(em) = c.emitting(animation, time).into_iter().find(|e| e.source == source) {
            advance(sim, &em, time, world, 0.0, first);
        }
    }

    /// Time since the last birth sample, including a whole tick if the
    /// cessation ended exactly on its next boundary.
    pub(super) fn remainder(&self) -> f32 {
        (self.fraction / HZ) as f32
    }

    fn done(&self, sim: &Particles) -> usize {
        let last = self.samples.len().saturating_sub(1);
        sim.last_sample()
            .map_or(self.start, |n| last.saturating_sub(self.through.saturating_sub(n) as usize))
    }

    pub(super) fn pending(&self, sim: &Particles) -> bool {
        self.done(sim) + 1 < self.samples.len()
    }

    /// Drain an individual view before drawing, or before handing it
    /// over to the stopped simulation. The newest pose is already made.
    pub(super) fn drain(&self, sim: &mut Particles, c: &Composed, em: &Emitting<'_>) {
        let done = self.done(sim);
        let last = self.samples.len().saturating_sub(1);
        if done >= last {
            return;
        }
        for i in done + 1..last {
            let s = &self.samples[i];
            let mut sources = c.emitting(s.animation.as_deref(), s.time).into_iter();
            if let Some(at) = sources.find(|e| e.source == em.source) {
                advance(sim, &at, s.time, s.world, STEP, self.through - (last - i) as u64);
            }
        }
        let s = &self.samples[last];
        advance(sim, em, s.time, s.world, STEP, self.through);
    }

    pub(super) fn draw<'a>(
        &self,
        sim: &mut Particles,
        c: &'a Composed,
        em: Emitting<'a>,
        world: Mat4,
        dt: f32,
        camera: Mat4,
    ) -> Vec<ParticleBatch> {
        let (mut drawn, mut time) = (em, self.current().1);
        if dt.is_finite() && dt > 0.0 {
            self.drain(sim, c, &drawn);
        } else if let Some((animation, t)) = sim.last_sample_playback()
            && (t != time || animation != drawn.animation.map(|a| a.name.as_str()))
            && let Some(at) =
                c.emitting(animation, t).into_iter().find(|e| e.source == drawn.source)
        {
            // The view can be older than the retained history. Use its
            // own actual sample, including scale zero and keyed sizes.
            drawn = at;
            time = t;
        }
        // A finite inherit_local particle is stored relative to the
        // sampled node. Keep that node even on extra camera draws, but
        // hang the whole model on the current host.
        sim.batches(
            drawn.model,
            drawn.animation,
            drawn.held_at.unwrap_or(time),
            &drawn.pose,
            world * drawn.transform,
            camera,
        )
    }
}

fn advance(sim: &mut Particles, em: &Emitting<'_>, time: f32, world: Mat4, dt: f32, number: u64) {
    sim.ground = world.w_axis.z;
    sim.update_sampled(
        em.model,
        em.animation,
        em.held_at.unwrap_or(time),
        dt,
        &em.pose,
        world * em.transform,
        number,
    );
}
