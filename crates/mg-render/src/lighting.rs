//! A view's lighting, before the renderer selects a mesh's lights.
use std::borrow::Cow;

use glam::Vec3;

use crate::reach::{LightGrid, Reaching};
use crate::scene::CUTOFF_RANGE_MULTIPLIER;
use crate::{Gpu, PointLight, Scene};

/// Default number of point lights per draw.
pub const MAX_LIGHTS: usize = 32;

/// One picture's lighting. Set it on the finished [`Scene`], including a
/// scene built by an area or preview. It changes neither shader quality
/// nor a lamp's shadow reach or caster budget.
///
/// ```
/// # fn picture(gpu: &mg_render::Gpu, scene: &mut mg_render::Scene) -> Result<(), &'static str> {
/// scene.lighting = Some(mg_render::Lighting::new(gpu, true, 64, 2.0, 1.5, 0.2)?);
/// # Ok(())
/// # }
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lighting {
    pub(crate) enhanced: bool,
    pub(crate) max_lights: usize,
    cutoff: f32,
    max_intensity: f32,
    intensity_at_range: f32,
}

impl Default for Lighting {
    fn default() -> Self {
        Self {
            enhanced: true,
            max_lights: MAX_LIGHTS,
            cutoff: CUTOFF_RANGE_MULTIPLIER,
            max_intensity: 1.5,
            intensity_at_range: 0.2,
        }
    }
}

impl Lighting {
    /// The light counts the renderer understands. Check [`Self::supports`]
    /// on the device that will draw the scene.
    pub const COUNTS: [usize; 6] = [3, 8, 16, 32, 64, 128];

    /// Whether one draw fits on this device. Both paths read storage
    /// buffers. The legacy path can use four vec4 arrays and a count, the
    /// indexed path two vec4s per light and an extra zero entry. For a
    /// frame with many distinct sets, see [`crate::Renderer::game_storage_limited`].
    pub fn supports(gpu: &Gpu, max_lights: usize) -> bool {
        let limits = gpu.device.limits();
        Self::COUNTS.contains(&max_lights)
            && (max_lights as u64 * 64 + 16).next_power_of_two()
                <= limits.max_storage_buffer_binding_size.min(limits.max_buffer_size)
    }

    /// The draw limit applies after testing which lights reach each
    /// mesh. Cutoff multiplies the radius (1–10), max intensity is 1–5,
    /// and intensity at the radius is 0.01–1. Reject invalid values and
    /// unsupported counts instead of substituting another setting.
    pub fn new(
        gpu: &Gpu,
        enhanced: bool,
        max_lights: usize,
        cutoff: f32,
        max_intensity: f32,
        intensity_at_range: f32,
    ) -> Result<Self, &'static str> {
        if !Self::supports(gpu, max_lights) {
            return Err("Unsupported number of lights per draw");
        }
        if !(1.0..=10.0).contains(&cutoff) {
            return Err("Cutoff multiplier must be between 1 and 10");
        }
        if !(1.0..=5.0).contains(&max_intensity) {
            return Err("Maximum intensity must be between 1 and 5");
        }
        if !(0.01..=1.0).contains(&intensity_at_range) {
            return Err("Intensity at range must be between 0.01 and 1");
        }
        Ok(Self { enhanced, max_lights, cutoff, max_intensity, intensity_at_range })
    }

    /// Enhanced lighting works in linear space. The older programs
    /// multiply gamma colors directly and use a quadratic denominator.
    pub(crate) fn color(self, linear: Vec3) -> Vec3 {
        if self.enhanced { linear } else { gamma(linear) }
    }

    /// The inverse maximum and the falloff factor with distance squared
    /// expressed as a fraction of the squared cutoff.
    pub fn attenuation_params(self) -> (f32, f32) {
        let inverse = |i: f32| if self.enhanced { i.powf(-2.2) } else { i.recip() };
        let max_inv = inverse(self.max_intensity);
        (max_inv, self.cutoff.powi(2) * (inverse(self.intensity_at_range) - max_inv))
    }

    /// PointLight already includes the default multiplier, including on
    /// bright lights. A scene may be drawn more than once.
    pub(crate) fn lights(self, lights: &[PointLight]) -> Cow<'_, [PointLight]> {
        if self.cutoff == CUTOFF_RANGE_MULTIPLIER {
            return Cow::Borrowed(lights);
        }
        let scale = self.cutoff / CUTOFF_RANGE_MULTIPLIER;
        Cow::Owned(lights.iter().map(|l| PointLight { cutoff: l.cutoff * scale, ..*l }).collect())
    }
}

/// The enhanced lighting uniforms for the default settings.
pub fn attenuation_params() -> (f32, f32) {
    Lighting::default().attenuation_params()
}

fn gamma(c: Vec3) -> Vec3 {
    c.max(Vec3::ZERO).powf(1.0 / 2.2)
}

/// The light tinted particles take at `at`, in gamma space. The area's
/// ambient and diffuse add as they are, whatever the particle's facing.
pub fn tint_light(scene: &Scene, at: Vec3) -> Vec3 {
    let settings = scene.lighting.unwrap_or_default();
    let lights = settings.lights(&scene.lights);
    let mut grid = LightGrid::new(&lights, settings.max_lights);
    tint(scene, &mut grid, &mut Vec::new(), at)
}

pub(crate) fn tint(
    scene: &Scene,
    grid: &mut LightGrid<'_>,
    scratch: &mut Vec<Reaching>,
    at: Vec3,
) -> Vec3 {
    let settings = scene.lighting.unwrap_or_default();
    let (max_inv, falloff) = settings.attenuation_params();
    let mut points = Vec3::ZERO;
    let mut add = |l: &PointLight| {
        let (d2, r2) = (l.position.distance_squared(at), l.cutoff * l.cutoff);
        if r2 > 0.0 && d2 <= r2 {
            let f = d2 / r2;
            let fade = if settings.enhanced { 1.0 - f } else { 1.0 };
            points += settings.color(l.color) * fade / (max_inv + falloff * f);
        }
    };
    if scene.lighting.is_some() && grid.lights.len() > settings.max_lights {
        grid.reaching(at, 0.0, scratch);
        for &(_, _, i) in scratch.iter() {
            add(&grid.lights[i as usize]);
        }
    } else {
        grid.lights.iter().for_each(add);
    }
    let visible = if settings.enhanced { gamma(points) } else { points };
    (gamma(scene.area.ambient) + gamma(scene.area.diffuse) + visible).min(Vec3::ONE)
}
