//! The textures kept: those no frame has drawn for a while are let go once
//! there is more of them than [`Kept::stale_bytes`] (the longest unused
//! first), so that the areas, models and galleries' pictures seen in a
//! session don't each leave their textures on the GPU for good. What is
//! drawn is never let go, however much it is.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use super::{Cache, Renderer};

/// How long a texture goes undrawn before it is stale: let go of when the
/// stale ones are too many.
pub(crate) const STALE_AFTER: Duration = Duration::from_secs(30);

/// The most a frame counts for on the textures' clock, however long it
/// was since the frame before.
const FRAME_GAP: Duration = Duration::from_secs(1);

/// How much of the stale textures is kept by default, bytes: a discrete
/// GPU's; an integrated one keeps less ([`STALE_TEXTURES_KEPT_INTEGRATED`]).
pub const STALE_TEXTURES_KEPT: u64 = 1 << 30;

/// The stale textures an integrated GPU keeps, bytes: its memory is the
/// system's, and small (a few hundred MB set aside, to 2 GB).
pub const STALE_TEXTURES_KEPT_INTEGRATED: u64 = 256 << 20;

/// When each material and texture was last drawn, and how much of what
/// isn't drawn now is kept.
#[derive(Debug)]
pub(crate) struct Kept {
    /// The time stamps are seconds of this clock: the time frames were
    /// drawn in, each frame counting for the time since the one before
    /// up to [`FRAME_GAP`] (a window left alone for an hour, drawing
    /// nothing, makes nothing stale: its next frame draws what it did).
    clock: Duration,
    /// When the last frame was drawn.
    last: Option<Instant>,
    /// This frame's stamp.
    pub(crate) now: u32,
    /// When each material (by its place among the renderer's groups) was
    /// last drawn.
    pub(crate) materials: Vec<u32>,
    /// When the textures were last looked over.
    checked: Option<u32>,
    /// How much of the stale textures is kept, bytes.
    pub(crate) stale_bytes: u64,
    /// How many textures have been let go so far (an image several names
    /// read is one).
    pub(crate) let_go: usize,
}

impl Default for Kept {
    fn default() -> Kept {
        Kept {
            clock: Duration::ZERO,
            last: None,
            now: 0,
            materials: Vec::new(),
            checked: None,
            stale_bytes: STALE_TEXTURES_KEPT,
            let_go: 0,
        }
    }
}

impl Kept {
    /// A frame begins at `at`: the clock moves on by the time since the
    /// last, up to [`FRAME_GAP`].
    fn frame_at(&mut self, at: Instant) {
        let gap = self.last.map_or(Duration::ZERO, |l| at.saturating_duration_since(l));
        self.last = Some(at);
        self.clock += gap.min(FRAME_GAP);
        self.now = self.clock.as_secs() as u32;
    }

    /// Notes that the frame draws with these materials.
    pub(crate) fn drawn(&mut self, materials: impl IntoIterator<Item = u32>) {
        let now = self.now;
        for m in materials {
            let m = m as usize;
            if m >= self.materials.len() {
                self.materials.resize(m + 1, 0);
            }
            self.materials[m] = now;
        }
    }
}

/// What the renderer's textures take on the GPU
/// ([`Renderer::texture_memory`]).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TextureMemory {
    /// The textures held, and their bytes in all: an image several names
    /// read (MTRs of one `texture0`) is one.
    pub textures: usize,
    pub bytes: u64,
    /// Of those, the bytes of the ones held uncompressed (RGBA8: TGA,
    /// PLT, a DDS the GPU can't take as it is).
    pub uncompressed: u64,
    /// Of those, the bytes of the ones not drawn for `STALE_AFTER`.
    pub stale: u64,
    /// How many have been let go so far, stale.
    pub let_go: usize,
}

impl Renderer {
    /// How much of the textures not drawn lately is kept on the GPU, bytes
    /// ([`STALE_TEXTURES_KEPT`] by default): past it, the longest unused
    /// are let go (read again when drawn again).
    pub fn set_stale_textures_kept(&mut self, bytes: u64) {
        self.kept.stale_bytes = bytes;
        self.kept.checked = None;
    }

    /// Moves the textures' clock on by `by`, as if frames had been drawn
    /// for that long since the last (for tests: what goes stale after a
    /// while).
    #[doc(hidden)]
    pub fn age_textures(&mut self, by: Duration) {
        self.kept.clock += by;
    }

    /// What the textures take on the GPU (every source's), and how much of
    /// it is stale.
    pub fn texture_memory(&self) -> TextureMemory {
        let mut m = TextureMemory { let_go: self.kept.let_go, ..Default::default() };
        for (_, cache) in self.all_caches() {
            for image in images_in(cache, &self.kept.materials) {
                let e = image.entry;
                m.textures += 1;
                m.bytes += e.bytes;
                if e.gpu.texture.format() == wgpu::TextureFormat::Rgba8Unorm {
                    m.uncompressed += e.bytes;
                }
                if self.stale(image.at) {
                    m.stale += e.bytes;
                }
            }
        }
        m
    }

    /// Stamps this frame's time: what is drawn in it is drawn now.
    pub(crate) fn begin_kept(&mut self) {
        self.kept.frame_at(Instant::now());
    }

    /// Every source's cache, by its source: the one drawn from first.
    fn all_caches(&self) -> impl Iterator<Item = (u64, &Cache)> {
        std::iter::once((self.source, &self.cache)).chain(self.caches.iter().map(|(s, c)| (*s, c)))
    }

    /// Whether what was last drawn at `at` is stale.
    fn stale(&self, at: u32) -> bool {
        self.kept.now.saturating_sub(at) >= STALE_AFTER.as_secs() as u32
    }

    /// Once a second at most: lets go of the caches of sources let go of
    /// ([`Renderer::let_go_of_gone_sources`]); and where the stale textures
    /// (every source's) take more than is kept of them, lets go of the
    /// longest unused until half that is left, and of only the materials,
    /// surfaces, and game-shader groups that bound those evicted textures,
    /// in their own source's cache. An image several names read goes with
    /// all of them, once none has been drawn lately: it takes its room as
    /// long as one is kept. Says how many textures were let go.
    pub(crate) fn let_go_of_stale_textures(&mut self) -> usize {
        if self.kept.checked == Some(self.kept.now) {
            return 0;
        }
        self.kept.checked = Some(self.kept.now);
        self.let_go_of_gone_sources();
        // (Not even all of them past what is kept: none can be stale past it.)
        let held: u64 = self.all_caches().map(|(_, c)| c.textures_bytes).sum();
        if held <= self.kept.stale_bytes {
            return 0;
        }
        // (An image's names in order: which of several as old goes first
        // does not change from run to run.)
        let mut stale: Vec<(u32, u64, Vec<&str>, u64)> = Vec::new();
        for (source, cache) in self.all_caches() {
            let images = images_in(cache, &self.kept.materials);
            stale.extend(images.into_iter().filter(|i| self.stale(i.at)).map(|mut i| {
                i.names.sort_unstable();
                (i.at, source, i.names, i.entry.bytes)
            }));
        }
        let mut bytes: u64 = stale.iter().map(|s| s.3).sum();
        if bytes <= self.kept.stale_bytes {
            return 0;
        }
        stale.sort_unstable();
        let mut count = 0;
        let mut gone: HashMap<u64, HashSet<String>> = HashMap::new();
        for (_, source, names, b) in stale {
            if bytes <= self.kept.stale_bytes / 2 {
                break;
            }
            bytes -= b;
            count += 1;
            gone.entry(source).or_default().extend(names.into_iter().map(String::from));
        }
        let mut gone_mats: HashSet<u32> = HashSet::new();
        for (source, gone_names) in gone {
            let cache = if source == self.source {
                Some(&mut self.cache)
            } else {
                self.caches.get_mut(&source)
            };
            if let Some(cache) = cache {
                gone_mats.extend(let_go_in(cache, &gone_names, &self.kept.materials));
            }
        }
        if !gone_mats.is_empty() {
            self.free_groups(&gone_mats);
        }
        self.kept.let_go += count;
        count
    }
}

/// An image of a cache's textures, as its names together hold it.
struct HeldImage<'a> {
    /// When any of them was last drawn: by its materials, or looked up.
    at: u32,
    names: Vec<&'a str>,
    /// One of them: what they share is the same in each.
    entry: &'a super::TextureEntry,
}

/// The images `cache`'s textures hold, each once (`drawn_at`: when each
/// material was last drawn, [`Kept::materials`]).
fn images_in<'a>(cache: &'a Cache, drawn_at: &[u32]) -> Vec<HeldImage<'a>> {
    let last = last_drawn_in(cache, drawn_at);
    let mut images: HashMap<usize, HeldImage<'a>> = HashMap::new();
    for (name, entry) in &cache.textures {
        let Some(e) = entry.as_deref() else { continue };
        let by_material = last.get(name.as_str()).copied().unwrap_or(0);
        let image = images.entry(e.image()).or_insert_with(|| HeldImage {
            at: e.used.load(Ordering::Relaxed),
            names: Vec::new(),
            entry: e,
        });
        image.at = image.at.max(by_material);
        image.names.push(name);
    }
    images.into_values().collect()
}

/// Lets go of the textures `gone` in `cache`, and of the materials that
/// bound them and the surfaces drawn with those: the materials' places
/// among the groups, for the renderer to free. (`drawn_at`: when each
/// material was last drawn, [`Kept::materials`].)
fn let_go_in(cache: &mut Cache, gone: &HashSet<String>, drawn_at: &[u32]) -> HashSet<u32> {
    // Preserve material-draw timestamps on retained textures before dropping
    // any materials referencing them.
    let last = last_drawn_in(cache, drawn_at);
    for (name, entry) in &cache.textures {
        if !gone.contains(name.as_str())
            && let (Some(e), Some(&at)) = (entry, last.get(name.as_str()))
        {
            e.used.fetch_max(at, Ordering::Relaxed);
        }
    }
    drop(last);
    for name in gone {
        cache.remove_texture(name);
    }
    cache.pictures.prune();
    let binds_gone = |key: &super::MaterialKey| {
        key.0.iter().flatten().chain([&key.1]).any(|n| gone.contains(texture_of(n)))
    };
    let mats: HashSet<u32> =
        cache.materials.iter().filter(|(key, _)| binds_gone(key)).map(|(_, &i)| i).collect();
    if !mats.is_empty() {
        cache.materials.retain(|_, i| !mats.contains(i));
        cache.particle_materials.retain(|_, slot| !mats.contains(slot));
        let surface_gone = |s: &super::Surface| {
            mats.contains(&s.material) || s.water_material.is_some_and(|(m, _)| mats.contains(&m))
        };
        cache.surfaces.retain(|_, list| !list.iter().any(surface_gone));
        cache.surfaces_prev.retain(|_, list| !list.iter().any(surface_gone));
    }
    mats
}

/// When each texture of `cache` a material binds was last drawn, by its
/// materials (`drawn_at`: when each was last drawn, [`Kept::materials`]).
fn last_drawn_in<'a>(cache: &'a Cache, drawn_at: &[u32]) -> HashMap<&'a str, u32> {
    let mut last: HashMap<&str, u32> = HashMap::new();
    for (key, &i) in &cache.materials {
        let at = drawn_at.get(i as usize).copied().unwrap_or(0);
        for name in key.0.iter().flatten().chain([&key.1]) {
            let e = last.entry(texture_of(name)).or_default();
            *e = (*e).max(at);
        }
    }
    last
}

/// The texture a material key's name binds: a texture's gray, as
/// Moonglow's own water draws it, is under the texture's name and
/// [`super::LOST_SUFFIX`], and kept in the texture's entry.
fn texture_of(name: &str) -> &str {
    name.strip_suffix(super::LOST_SUFFIX).unwrap_or(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The clock moves on with the frames: a window left alone an hour
    /// counts a second of it, and a frame's materials are stamped with
    /// its time.
    #[test]
    fn the_clock_is_the_frames_time() {
        let mut k = Kept::default();
        let t0 = Instant::now();
        k.frame_at(t0);
        k.frame_at(t0 + Duration::from_millis(500));
        k.frame_at(t0 + Duration::from_millis(2500));
        assert_eq!(k.clock, Duration::from_millis(1500), "a gap counts a second at most");
        k.frame_at(t0 + Duration::from_secs(3600));
        assert_eq!(k.now, 2, "an hour alone: a second");
        k.drawn([3, 1]);
        assert_eq!(k.materials, [0, 2, 0, 2]);
    }
}
