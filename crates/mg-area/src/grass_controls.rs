//! Per-picture changes to the grass the view has already chosen. The
//! grown models, their levels, the sight cache and wind poses stay shared.

use std::sync::Arc;

use glam::{Vec2, Vec3};
use mg_mdl::Mesh;
use mg_render::{Instance, MeshOverride, MeshState};

use crate::grass::{ROOT_DEPTH, SWAY_NODE, TUFT_FACES, TUFT_VERTICES};

/// A point that presses grass down and away from it, even at rest.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GrassMover {
    /// World position in meters, at the actor's feet.
    pub position: Vec3,
    /// Reach in meters, including vertical separation. Nonpositive radii
    /// and nonfinite movers have no effect.
    pub radius: f32,
}

/// Controls for [`AreaScene::scene_with_grass`](crate::AreaScene::scene_with_grass).
/// The default leaves grass as [`AreaScene::scene`](crate::AreaScene::scene) draws it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GrassOptions<'a> {
    /// Supply the current positions each frame. An empty slice lifts all
    /// pressure. The caller chooses which actors affect this view.
    pub movers: &'a [GrassMover],
    /// Distance in meters from the eye to each tuft's point on the ground.
    /// None or nonfinite leaves the usual view unlimited. Zero hides all grass.
    pub distance: Option<f32>,
    /// Meters over which tufts shrink to nothing just inside `distance`.
    /// Clamped to the distance. Zero or nonfinite gives a sharp edge.
    pub soft_edge: f32,
}

#[derive(Clone, Copy)]
struct Range {
    full: f32,
    end: f32,
}

impl Range {
    fn new(distance: Option<f32>, edge: f32) -> Self {
        let end = distance.filter(|d| d.is_finite()).unwrap_or(f32::INFINITY).max(0.0);
        let edge = if edge.is_finite() { edge.clamp(0.0, end) } else { 0.0 };
        Self { full: end - edge, end }
    }

    fn scale(self, distance: f32) -> f32 {
        if distance >= self.end {
            0.0
        } else if distance <= self.full {
            1.0
        } else {
            let t = (self.end - distance) / (self.end - self.full);
            t * t * (3.0 - 2.0 * t)
        }
    }
}

impl GrassOptions<'_> {
    pub(crate) fn apply(self, instances: &mut Vec<Instance>, eye: Vec3) {
        let range = Range::new(self.distance, self.soft_edge);
        if range.end.is_infinite() && self.movers.is_empty() {
            return;
        }
        let mut nearby = Vec::new();
        instances.retain_mut(|inst| {
            if !inst.grass {
                return true;
            }
            // Both tiles and merged chunks have rigid placements. Move
            // the eye and feet into that space once, down to the roots.
            let inverse = inst.transform.inverse();
            let local = |p| inverse.transform_point3(p) - Vec3::Z * ROOT_DEPTH;
            let eye = local(eye);
            let sway = inst
                .pose
                .as_ref()
                .and_then(|p| p.get(SWAY_NODE))
                .map_or(Vec3::ZERO, |m| m.w_axis.truncate());
            let mut state = None;
            let mut seen = false;
            for (i, mesh) in inst.model.meshes.iter().enumerate() {
                let nearest = |p: Vec3| p.distance(p.clamp(mesh.min, mesh.max));
                let change = if nearest(eye) >= range.end {
                    MeshOverride { hidden: true, ..Default::default() }
                } else {
                    nearby.clear();
                    for &m in self.movers {
                        if m.radius > 0.0 && m.radius.is_finite() && m.position.is_finite() {
                            let position = local(m.position);
                            if nearest(position) < m.radius {
                                nearby.push(GrassMover { position, ..m });
                            }
                        }
                    }
                    let inside =
                        (mesh.min - eye).abs().max((mesh.max - eye).abs()).length() < range.full;
                    if nearby.is_empty() && inside {
                        seen = true;
                        continue;
                    }
                    let data = inst.model.mesh_data(i).expect("grown grass mesh");
                    let count = mesh.index_count as usize / (3 * TUFT_FACES);
                    adjust(data, count, &nearby, eye, range, sway)
                };
                seen |= !change.hidden;
                // Most tiles have a single mesh. Drop an out-of-range
                // tile without allocating any state for it.
                if !seen && i + 1 == inst.model.meshes.len() {
                    return false;
                }
                if change.hidden || change.vertices.is_some() {
                    let state = state.get_or_insert_with(|| MeshState::new(&inst.model));
                    state.meshes[i] = change;
                }
            }
            inst.state = state.map(Arc::new);
            seen
        });
    }
}

/// Movement of the top as a fraction of the tuft's height. The sideways
/// push goes to zero at the center, where the tuft is pressed down most.
/// Both die away smoothly at the edge. Bound the push of crowded actors.
fn bend(foot: Vec3, movers: &[GrassMover]) -> Vec3 {
    let mut push = Vec2::ZERO;
    let mut pressure = 0.0_f32;
    for mover in movers {
        let offset = (foot - mover.position) / mover.radius;
        let r2 = offset.length_squared();
        if r2 < 1.0 {
            let weight = (1.0 - r2).powi(2);
            push += offset.truncate() * weight;
            pressure = pressure.max(weight);
        }
    }
    (push * 2.5).clamp_length_max(0.75).extend(-0.8 * pressure)
}

/// Only the prefix drawn at this level counts. Make a dynamic vertex
/// stream only when one of those tufts actually changes.
fn adjust(
    mesh: &Mesh,
    count: usize,
    movers: &[GrassMover],
    eye: Vec3,
    range: Range,
    sway: Vec3,
) -> MeshOverride {
    let mut changed = None;
    let mut seen = false;
    for (i, &[a, b, c, _]) in
        mesh.vertices.as_chunks::<TUFT_VERTICES>().0.iter().take(count).enumerate()
    {
        let foot = (Vec3::from(a) + Vec3::from(b)) * 0.5;
        let scale = if range.end.is_infinite() { 1.0 } else { range.scale(eye.distance(foot)) };
        seen |= scale > 0.0;
        let lean = bend(foot, movers);
        if scale == 1.0 && lean == Vec3::ZERO {
            continue;
        }
        let vertices = changed.get_or_insert_with(|| mg_render::model::mesh_vertices(mesh));
        let first = i * TUFT_VERTICES;
        let card = &mut vertices[first..first + TUFT_VERTICES];
        // The feet stay put under pressure. Shrink the whole card at
        // the sight edge, including the sway the skin adds afterwards.
        // At zero width both triangles collapse even in strong wind.
        let tip = lean * ((c[2] - b[2]) * scale) - sway * (1.0 - scale);
        for (corner, v) in card.iter_mut().enumerate() {
            let mut p = Vec3::from(v.pos);
            if scale < 1.0 {
                p = foot + (p - foot) * scale;
            }
            if corner >= 2 {
                p += tip;
            }
            v.pos = p.to_array();
        }
    }
    if !seen {
        return MeshOverride { hidden: true, ..Default::default() };
    }
    if let Some(vertices) = &mut changed {
        // Tiles supply tangents. Rigid merged chunks have generated
        // tangents and a second set of vertices for the reverse faces.
        let n = mesh.vertices.len();
        if vertices.len() == n {
            vertices.truncate(count * TUFT_VERTICES);
        } else if let Some(split) = mg_mdl::compile::handedness_split(mesh) {
            for (i, &original) in split.copies.iter().enumerate() {
                vertices[n + i].pos = vertices[original as usize].pos;
            }
        }
    }
    MeshOverride { vertices: changed, ..Default::default() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_edge_is_inside_the_limit_in_meters() {
        let soft = Range::new(Some(30.0), 4.0);
        assert_eq!(soft.scale(26.0), 1.0);
        assert_eq!(soft.scale(28.0), 0.5);
        assert_eq!(soft.scale(30.0), 0.0);
        assert_eq!(Range::new(None, 4.0).scale(500.0), 1.0);
        assert_eq!(Range::new(Some(0.0), 4.0).scale(0.0), 0.0);
        assert_eq!(Range::new(Some(4.0), 10.0).scale(2.0), 0.5);
        for edge in [0.0, -1.0, f32::NAN] {
            let hard = Range::new(Some(30.0), edge);
            assert_eq!(hard.scale(29.99), 1.0);
            assert_eq!(hard.scale(30.0), 0.0);
        }
    }

    #[test]
    fn actors_press_down_at_the_center_and_outward_on_either_side() {
        let actor = GrassMover { position: Vec3::ZERO, radius: 2.0 };
        let center = bend(Vec3::ZERO, &[actor]);
        assert_eq!(center, Vec3::Z * -0.8);
        let right = bend(Vec3::X, &[actor]);
        let left = bend(-Vec3::X, &[actor]);
        assert!(right.x > 0.0 && left.x == -right.x);
        assert!(right.z > center.z && right.z < 0.0);
        assert_eq!(bend(Vec3::X * 2.0, &[actor]), Vec3::ZERO);
        assert_eq!(bend(Vec3::Z * 3.0, &[actor]), Vec3::ZERO);
        assert!(bend(Vec3::X, &[actor; 20]).truncate().length() < 0.751);
        assert_eq!(bend(Vec3::X, &[]), Vec3::ZERO);
    }

    #[test]
    fn a_tuft_fades_with_its_wind_and_only_drawn_tufts_can_change() {
        let mut mesh = Mesh::default();
        for x in [5.0, 8.0, 10.0] {
            mesh.vertices.extend([[x, -0.5, 0.0], [x, 0.5, 0.0], [x, 0.5, 1.0], [x, -0.5, 1.0]]);
        }
        mesh.tangents = crate::grass_view::tuft_tangents(&mesh);
        let range = Range::new(Some(10.0), 4.0);
        let sway = Vec3::Y * 0.1;
        let draw = |count| adjust(&mesh, count, &[], Vec3::ZERO, range, sway);
        assert_eq!(draw(1), MeshOverride::default());
        assert_eq!(draw(2).vertices.unwrap().len(), 8);
        let v = draw(3).vertices.unwrap();
        let edge = Vec3::from(v[6].pos) + sway;
        assert!(edge.distance(Vec3::new(8.0, 0.3, 0.5)) < 1e-6);
        // The wind cannot open up the fully hidden card.
        assert_eq!(v[8].pos, v[9].pos);
        assert_eq!(v[10].pos, v[11].pos);
        assert!((Vec3::from(v[10].pos) + sway).distance(v[8].pos.into()) < 1e-6);
    }
}
