//! How long the GPU takes over a 3D view's picture, by its timestamps
//! (`wgpu::Features::TIMESTAMP_QUERY`, which not every backend has): a
//! timestamp before the picture's work and one after it, read back a few
//! frames later, without waiting for the GPU. The area view steps its
//! animations less often while its pictures cost more than a frame's
//! budget ([`animation_step`]).

use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};

use mg_render::Gpu;

/// How many pictures can be timed at once, their times not read back yet.
const SLOTS: u32 = 4;

/// A slot's state: free, its two timestamps asked to be read back, or
/// read back and ready.
const FREE: u8 = 0;
const MAPPING: u8 = 1;
const MAPPED: u8 = 2;

/// Where one slot's two timestamps are resolved into (a query resolve's
/// offset is a multiple of 256 bytes).
const SLOT_BYTES: u64 = wgpu::QUERY_RESOLVE_BUFFER_ALIGNMENT;

/// A 3D view's GPU clock: the pictures' times, smoothed.
pub(crate) struct GpuTimer {
    queries: wgpu::QuerySet,
    resolve: wgpu::Buffer,
    slots: Vec<Slot>,
    /// Nanoseconds a timestamp's tick is.
    period: f64,
    /// The slot a picture being drawn is timed in.
    timing: Option<usize>,
    /// The pictures' GPU time, milliseconds, smoothed over the last few
    /// read; `None` until one is.
    pub(crate) smoothed: Option<f32>,
    /// How many pictures were timed.
    pub(crate) read: u64,
}

impl std::fmt::Debug for GpuTimer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GpuTimer")
            .field("smoothed", &self.smoothed)
            .field("read", &self.read)
            .finish()
    }
}

struct Slot {
    buffer: wgpu::Buffer,
    state: Arc<AtomicU8>,
}

impl GpuTimer {
    /// A clock for `gpu`'s pictures, where its device takes timestamps.
    pub(crate) fn new(gpu: &Gpu) -> Option<GpuTimer> {
        if !gpu.device.features().contains(wgpu::Features::TIMESTAMP_QUERY) {
            return None;
        }
        let period = f64::from(gpu.queue.get_timestamp_period());
        if period.is_nan() || period <= 0.0 {
            return None;
        }
        let queries = gpu.device.create_query_set(&wgpu::QuerySetDescriptor {
            label: Some("picture times"),
            ty: wgpu::QueryType::Timestamp,
            count: 2 * SLOTS,
        });
        let resolve = gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("picture times resolved"),
            size: SLOT_BYTES * u64::from(SLOTS),
            usage: wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        let slots = (0..SLOTS)
            .map(|_| Slot {
                buffer: gpu.device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("picture times read"),
                    size: 16,
                    usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                }),
                state: Arc::new(AtomicU8::new(FREE)),
            })
            .collect();
        Some(GpuTimer { queries, resolve, slots, period, timing: None, smoothed: None, read: 0 })
    }

    /// Before a picture's work is sent: its first timestamp, in a slot of
    /// its own (none free: not timed).
    pub(crate) fn begin(&mut self, gpu: &Gpu) {
        // (What the GPU has finished, read back without waiting.)
        let _ = gpu.device.poll(wgpu::PollType::Poll);
        self.collect();
        self.timing = self.slots.iter().position(|s| s.state.load(Ordering::Acquire) == FREE);
        let Some(slot) = self.timing else { return };
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        self.stamp(&mut encoder, 2 * slot as u32);
        gpu.queue.submit([encoder.finish()]);
    }

    /// After its work is sent: its second timestamp, both read back as
    /// the GPU is done with them.
    pub(crate) fn end(&mut self, gpu: &Gpu) {
        let Some(slot) = self.timing.take() else { return };
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        let first = 2 * slot as u32;
        self.stamp(&mut encoder, first + 1);
        let at = SLOT_BYTES * slot as u64;
        encoder.resolve_query_set(&self.queries, first..first + 2, &self.resolve, at);
        let s = &self.slots[slot];
        encoder.copy_buffer_to_buffer(&self.resolve, at, &s.buffer, 0, 16);
        gpu.queue.submit([encoder.finish()]);
        s.state.store(MAPPING, Ordering::Release);
        let state = s.state.clone();
        s.buffer.map_async(wgpu::MapMode::Read, .., move |done| {
            // (Not read: the slot given back, the picture not timed.)
            state.store(if done.is_ok() { MAPPED } else { FREE }, Ordering::Release);
        });
    }

    /// A timestamp, written as an empty pass begins (which takes
    /// `TIMESTAMP_QUERY` alone, not timestamps within an encoder).
    fn stamp(&self, encoder: &mut wgpu::CommandEncoder, index: u32) {
        let _ = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("picture time"),
            timestamp_writes: Some(wgpu::ComputePassTimestampWrites {
                query_set: &self.queries,
                beginning_of_pass_write_index: Some(index),
                end_of_pass_write_index: None,
            }),
        });
    }

    /// Takes the times read back since the last picture.
    pub(crate) fn collect(&mut self) {
        for s in &self.slots {
            if s.state.load(Ordering::Acquire) != MAPPED {
                continue;
            }
            let ticks = s.buffer.slice(..).get_mapped_range().ok().and_then(|data| {
                let stamp = |i: usize| {
                    Some(u64::from_le_bytes(data.get(i * 8..i * 8 + 8)?.try_into().ok()?))
                };
                stamp(1)?.checked_sub(stamp(0)?)
            });
            s.buffer.unmap();
            s.state.store(FREE, Ordering::Release);
            // (A clock that went back, or a time past a second: not a
            // picture's, left out.)
            let Some(ms) = ticks.map(|t| (t as f64 * self.period / 1e6) as f32) else { continue };
            if !(0.0..1000.0).contains(&ms) {
                continue;
            }
            self.smoothed = Some(smoothed(self.smoothed, ms));
            self.read += 1;
        }
    }
}

/// How much of each new time the smoothed time takes in: a picture's
/// cost settles over about five of them, and one slow picture (a texture
/// uploaded, a program made) moves the step little.
const SMOOTHING: f32 = 0.2;

fn smoothed(was: Option<f32>, ms: f32) -> f32 {
    match was {
        Some(was) => was + (ms - was) * SMOOTHING,
        None => ms,
    }
}

/// The GPU's share of a frame's budget a picture may take (144 a second,
/// as much again for the GPU as for the processor: 6.94 ms), in ms.
pub(crate) const PICTURE_BUDGET_MS: f32 = 1000.0 / 144.0;

/// The longest the animations' step grows to, seconds: five steps a
/// second still move.
pub(crate) const LONGEST_STEP: f32 = 0.2;

/// How often a view's animations step, seconds, for pictures that take
/// the GPU `gpu_ms` (smoothed; `None`: not timed): `step` (the usual
/// 25 a second) while a picture is within a frame's budget, and longer by
/// as much as it is over (a picture of 14 ms twice as long), so the
/// pictures' share of the GPU stays what it is at the budget and the
/// frames between them, the interface's, are not kept waiting; at most
/// [`LONGEST_STEP`]. What a picture shows at a moment is the same (the
/// animations go by the clock): only how many are drawn changes.
pub(crate) fn animation_step(step: f32, gpu_ms: Option<f32>) -> f32 {
    match gpu_ms {
        Some(ms) if ms > PICTURE_BUDGET_MS => (step * ms / PICTURE_BUDGET_MS).min(LONGEST_STEP),
        _ => step,
    }
    .max(step)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_step_grows_only_past_the_budget() {
        assert_eq!(animation_step(0.04, None), 0.04);
        assert_eq!(animation_step(0.04, Some(1.0)), 0.04);
        assert_eq!(animation_step(0.04, Some(PICTURE_BUDGET_MS)), 0.04);
        let twice = animation_step(0.04, Some(2.0 * PICTURE_BUDGET_MS));
        assert!((twice - 0.08).abs() < 1e-6, "{twice}");
        assert_eq!(animation_step(0.04, Some(500.0)), LONGEST_STEP);
        // (A step already longer is not made shorter.)
        assert_eq!(animation_step(0.5, Some(500.0)), 0.5);
    }

    #[test]
    fn one_slow_picture_moves_the_time_little() {
        let mut t = None;
        for _ in 0..20 {
            t = Some(smoothed(t, 4.0));
        }
        let after = smoothed(t, 40.0);
        assert!(after < PICTURE_BUDGET_MS * 1.8, "{after}");
        let mut t = Some(4.0);
        for _ in 0..20 {
            t = Some(smoothed(t, 14.0));
        }
        assert!((t.unwrap() - 14.0).abs() < 0.2, "settles: {t:?}");
    }
}
