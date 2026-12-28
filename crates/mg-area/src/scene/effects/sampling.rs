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
                through: self.next,
                start: 0,
                samples: VecDeque::new(),
            }));
        }
    }

    /// A caller-requested cessation starts now. Queued clips and loops
    /// are already handled by the fixed player's own sequence.
    pub(crate) fn change_to(&mut self, player: &Player) {
        if let Some(clock) = &mut self.clock {
            clock.player = player.clone();
            clock.before_change = clock.fraction;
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
    ) {
        let Some(clock) = &mut self.clock else { return };
        let Some(world) = world else {
            clock.samples.clear();
            clock.player.step(dt, &|n| c.animation(n), &mut Vec::new());
            clock.fraction = 0.0;
            clock.before_change = 0.0;
            return;
        };
        let from = previous.map_or(world, |d| d.world);
        if clock.samples.is_empty() {
            clock.record(from);
        }
        if dt == 0.0 {
            return;
        }
        // Keep a few boundaries for a view drawn less often, plus all
        // of this step. Each simulator reads them with its own cursor.
        while clock.samples.len() > RECENT {
            clock.samples.pop_front();
        }
        clock.start = clock.samples.len() - 1;
        let ticks = clock.fraction + f64::from(dt) * HZ;
        // A sum of f32 substeps can land a few ulps short of a tick.
        // Snap only at whole boundaries, without losing tiny steps.
        let nearest = ticks.round();
        let ticks = if nearest >= 1.0 && (nearest - ticks).abs() <= (2.0e-7 * nearest).max(1.0e-5) {
            nearest
        } else {
            ticks
        };
        clock.fraction = ticks.fract();
        let count = (ticks as usize).min(MAX_STEPS);
        let find = |n: Option<&str>| c.animation(n);
        let mut heard = Vec::new();
        if ticks.floor() > MAX_STEPS as f64 {
            // Skip excess time in one lookup, then sample the recent
            // motion. Never loop or allocate in proportion to a stall.
            let skip = (ticks.floor() - MAX_STEPS as f64 - clock.before_change) / HZ;
            clock.before_change = 0.0;
            clock.player.step(skip as f32, &find, &mut heard);
            heard.clear();
        }
        for left in (0..count).rev() {
            let elapsed = (1.0 - std::mem::take(&mut clock.before_change)) / HZ;
            clock.player.step(elapsed as f32, &find, &mut heard);
            heard.clear();
            let ago = (left as f64 + clock.fraction) / HZ;
            let weight = (ago / f64::from(dt)).clamp(0.0, 1.0) as f32;
            let mut at = world;
            at.w_axis += (from.w_axis - world.w_axis) * weight;
            clock.through = clock.through.wrapping_add(1);
            clock.record(at);
        }
    }
}

impl Clock {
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

    /// Anchor trails and start single particles once, at the beginning
    /// of the first interval this simulation sees.
    pub(super) fn start(&self, sim: &mut Particles, c: &Composed, source: usize, world: Mat4) {
        let (animation, time, world) = match self.samples.get(self.start) {
            Some(s) => (s.animation.as_deref(), s.time, s.world),
            None => (self.player.animation(), self.player.time(), world),
        };
        let first = self.through - self.samples.len().saturating_sub(self.start + 1) as u64;
        if let Some(em) = c.emitting(animation, time).into_iter().find(|e| e.source == source) {
            advance(sim, &em, time, world, 0.0, first);
        }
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
        let last = self.samples.len().saturating_sub(1);
        let done = sim
            .last_sample()
            .map_or(self.start, |n| last.saturating_sub(self.through.saturating_sub(n) as usize));
        if done < last {
            let source = drawn.source;
            let sample = |s: &Sample| {
                c.emitting(s.animation.as_deref(), s.time).into_iter().find(|e| e.source == source)
            };
            if dt.is_finite() && dt > 0.0 {
                for i in done + 1..last {
                    let s = &self.samples[i];
                    if let Some(at) = sample(s) {
                        advance(sim, &at, s.time, s.world, STEP, self.through - (last - i) as u64);
                    }
                }
                advance(sim, &drawn, time, self.samples[last].world, STEP, self.through);
            } else if let Some(at) = sample(&self.samples[done]) {
                drawn = at;
                time = self.samples[done].time;
            }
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
