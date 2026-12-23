//! A view through foreground walls, shared by drawing and picking.

use glam::{Mat4, Vec2, Vec3, Vec3Swizzles};

use crate::{Camera, Instance};

/// Open a view through tiles and static placeables in front of a player.
/// Set [`crate::Scene::cutaway`] to `None` to show the walls again.
/// The camera can look elsewhere. Shadows and collision geometry stay intact.
/// The built-in shader and the game's standard lit shaders support the
/// opening. Custom programs choose whether to use the keyhole uniforms.
///
/// ```
/// use glam::Vec3;
/// use mg_render::{Camera, Cutaway, Scene};
///
/// let mut scene = Scene::default();
/// let feet = Vec3::new(6.0, 8.0, 0.0);
/// let camera = Camera::orbit(feet + Vec3::Z, 10.0, 0.5, 0.4);
/// scene.cutaway = Some(Cutaway {
///     player: feet, min_diameter: 0.4, max_diameter: 0.9, min_height: 1.0,
/// });
/// let opening = scene.cutaway.and_then(|c| c.project(&camera, 16.0 / 9.0));
/// // Keep the ground under the player when picking.
/// assert!(!opening.unwrap().cuts(feet));
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cutaway {
    /// World position at the feet of the player as drawn in this frame.
    pub player: Vec3,
    /// Smallest diameter, a positive fraction of the shorter screen dimension.
    pub min_diameter: f32,
    /// Largest diameter, at least the minimum, for walls near the camera.
    pub max_diameter: f32,
    /// Keep geometry up to this many meters above the player's feet (zero or more).
    pub min_height: f32,
}

/// A [`Cutaway`] projected once per camera, ready for many pick hits.
#[derive(Debug, Clone, Copy)]
pub struct ProjectedCutaway {
    pub(crate) settings: Cutaway,
    pub(crate) center: Vec2,
    pub(crate) depth: f32,
    pub(crate) limit: f32,
    scale: Vec2,
    vp: Mat4,
}

impl Instance {
    /// Whether this instance represents scenery subject to a cutaway.
    /// Receiving shadows alone never opts an object in.
    pub fn can_cut_away(&self) -> bool {
        (self.tile || self.static_placeable) && !self.grass && !self.unlit
    }
}

impl Cutaway {
    /// Project using the same camera and width / height ratio as the
    /// picture. Invalid settings or a player behind the eye give no opening.
    pub fn project(self, camera: &Camera, aspect: f32) -> Option<ProjectedCutaway> {
        let vp = camera.projection(aspect) * camera.view();
        let clip = vp * self.player.extend(1.0);
        if !clip.is_finite()
            || clip.w <= camera.near.max(0.0)
            || !aspect.is_finite()
            || aspect <= 0.0
            || !self.min_diameter.is_finite()
            || self.min_diameter <= 0.0
            || !self.max_diameter.is_finite()
            || self.max_diameter < self.min_diameter
            || !self.min_height.is_finite()
            || self.min_height < 0.0
        {
            return None;
        }
        let center = clip.truncate().truncate() / clip.w;
        // The game's vertex shader shortens the cone as the camera
        // looks down. Keep the far end in front of the player even
        // when looking up. Use axial depth for an off-axis player.
        let bias = (90.0 - crate::game::pitch_yaw(camera.eye, camera.target).0) / 45.0;
        let depth = clip.w + bias.min(0.0);
        Some(ProjectedCutaway {
            settings: self,
            center,
            depth,
            limit: depth - bias,
            scale: Vec2::new(aspect.max(1.0), aspect.recip().max(1.0)),
            vp,
        })
    }
}

impl ProjectedCutaway {
    /// Does this world-space hit on an eligible surface fall in the hole?
    /// Test each crossing, nearest first. A wall behind the player or
    /// below the opening can still be hit on the same model.
    pub fn cuts(&self, hit: Vec3) -> bool {
        let c = &self.settings;
        let height = hit.z - c.min_height - c.player.z;
        if height <= 0.0 {
            return false;
        }
        let clip = self.vp * hit.extend(1.0);
        let offset = clip.w - self.limit;
        if clip.w <= 0.0 || offset >= 0.0 {
            return false;
        }
        let diameter = (c.min_diameter
            + (c.max_diameter - c.min_diameter) * c.min_diameter * 12.5 / clip.w)
            .clamp(c.min_diameter, c.max_diameter);
        let delta = (clip.truncate().truncate() / clip.w - self.center) * self.scale;
        let r2 = delta.length_squared() / (diameter * diameter);
        if r2 >= 1.0 {
            return false;
        }
        let noise = 0.5 + 0.5 * simplex(hit);
        (1.0 - r2 - 0.35 * noise + 0.5 / offset) * height.min(1.0) >= 0.3
    }
}

// The gradient lattice sampled by the game's keyhole edge. Evaluate
// the four corners of a 3D simplex in world space, including the
// octahedral gradient fold. No texture or frame clock is involved.
fn simplex(p: Vec3) -> f32 {
    let cell = (p + p.dot(Vec3::splat(1.0 / 3.0))).floor();
    let d = p - cell + cell.dot(Vec3::splat(1.0 / 6.0));
    let order = Vec3::select(d.cmpge(d.yzx()), Vec3::ONE, Vec3::ZERO);
    let opposite = Vec3::ONE - order.zxy();
    let corners = [Vec3::ZERO, order.min(opposite), order.max(opposite), Vec3::ONE];
    let mut value = 0.0;
    for (k, corner) in corners.into_iter().enumerate() {
        let q = d - corner + k as f32 / 6.0;
        let falloff = (0.6 - q.length_squared()).max(0.0);
        if falloff == 0.0 {
            continue;
        }
        let permute = |x: f32| ((34.0 * x + 1.0) * x) % 289.0;
        let v = cell.rem_euclid(Vec3::splat(289.0)) + corner;
        let i = permute(v.x + permute(v.y + permute(v.z))) % 49.0;
        let xy = Vec2::new((i / 7.0).floor(), i % 7.0) * (2.0 / 7.0) - 13.0 / 14.0;
        let z = 1.0 - xy.x.abs() - xy.y.abs();
        let xy = if z <= 0.0 { xy - xy.signum() } else { xy };
        value += falloff.powi(4) * xy.extend(z).normalize().dot(q);
    }
    42.0 * value
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pick_uses_the_projected_player_and_the_shorter_side() {
        let camera = Camera {
            eye: Vec3::new(0., -10., 5.),
            target: Vec3::new(0., 0., 5.),
            fov_y: std::f32::consts::FRAC_PI_2,
            near: 0.1,
            far: 100.,
        };
        let cut = Cutaway {
            player: Vec3::new(4., 0., 0.),
            min_diameter: 0.4,
            max_diameter: 0.9,
            min_height: 1.,
        };
        let center = camera.eye.lerp(cut.player, 0.4);
        for aspect in [0.75, 2.0] {
            let hole = cut.project(&camera, aspect).unwrap();
            assert!(hole.cuts(center));
            assert!(!hole.cuts(camera.eye.lerp(camera.target, 0.4)));
            assert!(!hole.cuts(cut.player + Vec3::Z * 2.0));
            assert!(!hole.cuts(camera.eye.lerp(cut.player, 0.9)));
            let outside = 4.0 * aspect.min(1.0) * cut.max_diameter;
            assert!(!hole.cuts(center + Vec3::X * outside));
            assert!(!hole.cuts(center + Vec3::Z * outside));
        }
        for invalid in [
            Cutaway { player: camera.eye - Vec3::Y, ..cut },
            Cutaway { player: Vec3::NAN, ..cut },
            Cutaway { max_diameter: 0.2, ..cut },
            Cutaway { min_diameter: 0., ..cut },
            Cutaway { min_height: f32::NAN, ..cut },
        ] {
            assert!(invalid.project(&camera, 1.0).is_none());
        }
    }
}
