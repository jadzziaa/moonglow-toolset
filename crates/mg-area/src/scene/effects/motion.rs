//! Effects positioned from the current poses or a flight clock.

use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Weak};

use glam::{Mat4, Vec3};
use mg_preview::play::{Mode, Play, Player};
use mg_preview::vfx::{self, Hook};
use mg_render::Gpu;
use mg_rules::GameData;

use super::{AreaScene, Effect, EffectError, EffectKey, EffectModel, Live, ObjectKey, target};
use crate::AreaModel;
use crate::live::Entry;
use crate::scene::Shown;

/// A projectile's travel model, named directly or by a row in `spells.2da`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Projectile<'a> {
    Model(&'a str),
    Spell(u32),
}

#[derive(Debug)]
pub(crate) enum Anchor {
    Object,
    Location(Mat4),
    Beam(Box<Beam>),
    Flight { start: Vec3, end: Vec3, seconds: f32, age: f32 },
}

#[derive(Debug)]
pub(crate) struct Beam {
    keys: [ObjectKey; 2],
    hooks: [Hook; 2],
    // Keep the allocation's identity without keeping its models alive.
    bound: [Option<(Weak<Shown>, Option<usize>)>; 2],
    transform: Mat4,
    ends: Option<[Vec3; 2]>,
}

pub(super) enum Position {
    Pending,
    Ended,
    Draw(Option<Mat4>),
}

/// Keep the right axis horizontal. The shortest rotation from +Y can
/// roll a pitched model upside down when it points south.
fn facing(at: Vec3, direction: Vec3) -> Mat4 {
    let forward = direction.normalize_or(Vec3::Y);
    let right = forward.cross(Vec3::Z).normalize_or(Vec3::X);
    let up = right.cross(forward);
    Mat4::from_cols(right.extend(0.), forward.extend(0.), up.extend(0.), at.extend(1.))
}

impl Anchor {
    pub(crate) fn moving(&self) -> bool {
        matches!(self, Self::Flight { .. } | Self::Beam(_))
    }

    pub(crate) fn beam_keys(&self) -> &[ObjectKey] {
        match self {
            Self::Beam(b) => &b.keys,
            _ => &[],
        }
    }

    pub(super) fn ends(&self) -> Option<[Vec3; 2]> {
        match self {
            Self::Beam(b) => b.ends,
            _ => None,
        }
    }

    pub(super) fn step(
        &mut self,
        scene: &AreaScene,
        area: &AreaModel,
        at: &HashMap<ObjectKey, usize>,
        objects: &BTreeMap<ObjectKey, Entry>,
        dt: f32,
    ) -> Position {
        match self {
            Self::Object => Position::Draw(None),
            Self::Location(at) => Position::Draw(Some(*at)),
            Self::Flight { start, end, seconds, age } => {
                *age += dt;
                if *age >= *seconds {
                    return Position::Ended;
                }
                let point = start.lerp(*end, *age / *seconds);
                Position::Draw(Some(facing(point, *end - *start)))
            }
            Self::Beam(beam) => beam.step(scene, area, at, objects),
        }
    }
}

impl Beam {
    fn step(
        &mut self,
        scene: &AreaScene,
        area: &AreaModel,
        at: &HashMap<ObjectKey, usize>,
        objects: &BTreeMap<ObjectKey, Entry>,
    ) -> Position {
        // Bind either endpoint as soon as available, even while waiting
        // for the other. Never fall back to a rest pose or another hook.
        let mut points = [None; 2];
        for (i, point) in points.iter_mut().enumerate() {
            let key = self.keys[i];
            let posed = at.get(&key).and_then(|&index| {
                let shown = scene.objects.get(index)?.as_ref()?;
                let drawn = objects.get(&key)?.drawn.as_ref()?;
                (drawn.look == Arc::as_ptr(shown) as usize && !drawn.stale).then_some((
                    &area.objects[index],
                    shown,
                    &drawn.pose,
                ))
            });
            let Some((o, shown, pose)) = posed else {
                if self.bound[i].is_some() {
                    return Position::Ended;
                }
                continue;
            };
            let node = if let Some((look, node)) = &self.bound[i] {
                if look.as_ptr() != Arc::as_ptr(shown) {
                    return Position::Ended;
                }
                *node
            } else {
                let model = &shown.composed.base().model;
                let Some(node) = vfx::hook_node(model, target(o.kind), self.hooks[i]) else {
                    return Position::Ended;
                };
                self.bound[i] = Some((Arc::downgrade(shown), node));
                node
            };
            let local = match node {
                Some(n) => {
                    let Some(m) = pose.base().get(n) else { return Position::Ended };
                    m.w_axis.truncate()
                }
                None => Vec3::ZERO,
            };
            *point = Some(o.model_transform().transform_point3(local));
        }
        let [Some(start), Some(end)] = points else { return Position::Pending };
        let world = facing(start, end - start) * self.transform;
        if !world.is_finite() || !end.is_finite() {
            return Position::Ended;
        }
        self.ends = Some([world.w_axis.truncate(), end]);
        Position::Draw(Some(world))
    }
}

impl AreaScene {
    /// Joins two posed hooks with a beam from `visualeffects.2da` (type
    /// `B`, [`vfx::beam`]). The optional affine transform is local to the
    /// source with +Y toward the target and +Z kept upright. A vertical
    /// beam keeps +X to the right. Coincident hooks use the world axes.
    /// Translation moves the start in meters. The far end stays on its hook.
    ///
    /// The beam waits for both objects to be added to [`Live`] and posed.
    /// A missing hook on a posed model ends it, as does losing or replacing
    /// either object. Call [`Live::add`] again for a replacement even when
    /// it has the same key and appearance. [`Live::cancel_effect`] cancels
    /// the occurrence immediately, including while pending.
    #[allow(clippy::too_many_arguments)]
    pub fn apply_beam(
        &mut self,
        gpu: &Gpu,
        game: &GameData,
        live: &mut Live,
        effect: EffectKey,
        row: u32,
        from: (ObjectKey, Hook),
        to: (ObjectKey, Hook),
        transform: Option<Mat4>,
    ) -> Result<(), EffectError> {
        let transform = super::affine_transform(transform.unwrap_or(Mat4::IDENTITY))?;
        let fx = vfx::row(game, row).ok_or(EffectError::NoRow(row))?;
        let (name, clip) = vfx::beam(game, &fx).ok_or(EffectError::NoBeam(row))?;
        let anchor = Anchor::Beam(Box::new(Beam {
            keys: [from.0, to.0],
            hooks: [from.1, to.1],
            bound: [None, None],
            transform,
            ends: None,
        }));
        let clips = clip.as_deref().into_iter().chain(["duration", "cast01", "default", "impact"]);
        let beam = self.moving_model(gpu, game, &name, clips, Some(row), anchor)?;
        live.insert_effect(None, effect, beam);
        Ok(())
    }

    /// Launches one straight flight between fixed world positions in
    /// meters, facing along +Y with the same upright axes as
    /// [`Self::apply_beam`]. `seconds` must be finite and positive. The first
    /// [`Self::step`] shows the start at age zero regardless of frame time.
    /// Subsequent steps advance the model until its age reaches `seconds`,
    /// when it disappears and emits [`crate::Notice::EffectEnded`].
    ///
    /// An impact is a separate [`Self::apply_effect_at`] with its own key,
    /// visual effect row and position. It can be applied without a flight.
    /// Reusing a key replaces its previous occurrence on success.
    ///
    /// ```no_run
    /// # use mg_area::{AreaModel, AreaScene, EffectError, Live};
    /// # fn launch(gpu: &mg_render::Gpu, game: &mg_rules::GameData, area: &AreaModel,
    /// #           scene: &mut AreaScene, live: &mut Live) -> Result<(), EffectError> {
    /// use glam::Vec3;
    /// use mg_area::{EffectKey, ObjectKey, Projectile};
    /// use mg_preview::vfx::Hook;
    ///
    /// let a = ObjectKey(10);
    /// let b = ObjectKey(11);
    /// live.add(a);
    /// live.add(b);
    /// scene.apply_beam(gpu, game, live, EffectKey(1), 73,
    ///     (a, Hook::Head), (b, Hook::Impact), None)?;
    /// scene.apply_projectile(gpu, game, live, EffectKey(2), Projectile::Spell(58),
    ///     Vec3::new(2., 4., 1.), Vec3::new(9., 4., 1.), 0.708)?;
    /// scene.step(area, live, 0.0);
    /// // Each frame, draw both scene_live and particles_live after stepping.
    /// scene.step(area, live, 0.354);
    /// live.cancel_effect(EffectKey(1));
    /// # Ok(())
    /// # }
    /// ```
    #[allow(clippy::too_many_arguments)]
    pub fn apply_projectile(
        &mut self,
        gpu: &Gpu,
        game: &GameData,
        live: &mut Live,
        effect: EffectKey,
        projectile: Projectile<'_>,
        start: Vec3,
        end: Vec3,
        seconds: f32,
    ) -> Result<(), EffectError> {
        if !seconds.is_finite() || seconds <= 0.0 {
            return Err(EffectError::InvalidDuration);
        }
        if !(end - start).is_finite() {
            return Err(EffectError::InvalidTransform);
        }
        let model;
        let name = match projectile {
            Projectile::Model(name) => name,
            Projectile::Spell(row) => {
                model = vfx::projectile(game, row).ok_or(EffectError::NoProjectile(row))?;
                &model
            }
        };
        let anchor = Anchor::Flight { start, end, seconds, age: 0.0 };
        let shot = self.moving_model(gpu, game, name, ["travel01", "default"], None, anchor)?;
        live.insert_effect(None, effect, shot);
        Ok(())
    }

    fn moving_model<'a>(
        &mut self,
        gpu: &Gpu,
        game: &GameData,
        name: &str,
        clips: impl IntoIterator<Item = &'a str>,
        row: Option<u32>,
        anchor: Anchor,
    ) -> Result<Effect, EffectError> {
        let composed = self
            .placed_model(gpu, game, name)
            .ok_or_else(|| EffectError::NoModel(name.to_string()))?;
        let mut player = Player::new();
        if let Some(clip) = clips.into_iter().find(|n| composed.animation(Some(n)).is_some()) {
            player.play(Play::new(clip, Mode::Loop));
        }
        let model = EffectModel::new(composed, None, false, player, 0.0);
        Ok(Effect {
            serial: 0,
            row,
            lasting: true,
            models: vec![model],
            lamps: Vec::new(),
            anchor,
            removed: false,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pitched_effects_stay_upright_around_the_compass_and_across_south() {
        let check = |yaw: f32, pitch: f32| {
            // Yaw about world Z, then pitch about the model's right axis.
            let want = Mat4::from_rotation_z(yaw) * Mat4::from_rotation_x(pitch);
            let direction = want.y_axis.truncate() * 5.;
            let got = facing(Vec3::ZERO, direction);
            assert!(got.abs_diff_eq(want, 1e-5), "{yaw} {pitch}: {got:?}");
        };
        for i in 0..16 {
            let yaw = i as f32 * std::f32::consts::TAU / 16.;
            for pitch in [-1.2, -0.1, 0.1, 1.2] {
                check(yaw, pitch);
            }
        }
        for i in -20..=20 {
            check(std::f32::consts::PI + i as f32 * 0.001, -0.01);
        }
    }

    #[test]
    fn vertical_and_coincident_effects_have_a_stable_right_axis() {
        let at = Vec3::new(6., 4., 1.);
        for (direction, forward, up) in [
            (Vec3::Z, Vec3::Z, -Vec3::Y),
            (-Vec3::Z, -Vec3::Z, Vec3::Y),
            (Vec3::ZERO, Vec3::Y, Vec3::Z),
        ] {
            let got = facing(at, direction);
            assert!(got.is_finite());
            assert_eq!(got.x_axis.truncate(), Vec3::X);
            assert_eq!(got.y_axis.truncate(), forward);
            assert_eq!(got.z_axis.truncate(), up);
            assert_eq!(got.w_axis.truncate(), at);
        }
    }
}
