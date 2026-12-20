//! Dangly meshes: vertices that lag behind their mesh when it moves and
//! spring back (hair, cloaks, pennants). The game simulates them on the
//! CPU; this is its rule as the client's pictures of test strips show it,
//! no cape, hair, robe or tail measured (looked at in one run of the
//! game's own creatures, where no swing could be told at that distance;
//! `docs/animated-objects-proposal.md`, "Dangly meshes: the client's
//! rule"; `client_render/dangly.rs` in mg-corpus-tests):
//!
//! - each vertex is a damped spring anchored at its place on its node,
//!   simulated in the model's own space: what moves the node in the
//!   model (an animation) swings it, the object moving through the world
//!   does not, as the test strips showed, where none could be told (the
//!   caller gives the model's transform, not the world's);
//! - a vertex's constraint `c` both holds it and stiffens it: it strays at
//!   most `displacement` × (1 − c / 255) metres from its anchor, and its
//!   spring's stiffness is [`STIFFNESS`] × `tightness` × c / 127.5; a
//!   constraint of 0 or of 255 (or above) is fixed;
//! - `period` damps it: [`DAMPING`] × `period` per second. From 60 up
//!   the game locks the mesh, and so does this.
//!
//! The same movement can take different times at different frame rates.
//! In the client's pictures the vertex advances on each presented frame,
//! even when the world clock shown in two successive pictures is the same.
//! We use the measured range of steps and coefficients for the strips.
//! The proposal records the trials and the limits of this approximation.

use std::sync::Arc;

use glam::{Mat4, Vec3};
use mg_mdl::MeshExtra;

use crate::model::{GpuModel, Vertex, uploaded};
use crate::scene::MeshState;

/// Effective seconds per positive frame, from the client strips with
/// steady frames and pairs of short and long frames.
const SHORTEST: f32 = 0.0128;
const LONGEST: f32 = 0.0347;
/// Below this speed (m/s) a vertex is at rest.
const REST: f32 = 1e-4;

/// Below this distance (m) from its anchor a vertex at rest is on it.
const ON: f32 = 1e-4;

/// Below this distance (m) from their anchors a mesh's vertices are drawn
/// as the model has them, whether or not they are moving: a creature's
/// breathing swings its hair and chest by less (a fifth of a pixel 1 m
/// away on a 1440-pixel-high screen), and so does not upload them anew
/// every frame.
pub const SHOWN: f32 = 2e-4;

/// A spring's stiffness (s⁻²) per unit of tightness at a constraint of
/// 127.5, estimated from the client positions one frame apart.
pub const STIFFNESS: f32 = 64.0;
/// A spring's damping (s⁻¹) per unit of period, from the same trials.
pub const DAMPING: f32 = 1.5;
/// The stiffest spring simulated (its angular frequency, rad/s): the
/// steps keep stable to it.
const STIFFEST: f32 = 120.0;

/// The dangly meshes of one model instance. A clone shares the meshes'
/// shapes (their vertices at rest and limits), so one made for a model
/// ([`Dangly::new`]) is cloned for each object that shows it.
#[derive(Debug, Clone, Default)]
pub struct Dangly {
    meshes: Vec<DanglyMesh>,
}

/// What a dangly mesh is, made once for its model.
#[derive(Debug)]
struct Shape {
    /// Index in [`GpuModel::meshes`].
    mesh: usize,
    node: usize,
    rest: Vec<Vertex>,
    /// The vertices that may stray (in `rest`): the others are drawn
    /// where the model has them, and not simulated.
    free: Vec<u32>,
    /// Per free vertex: how far it may stray, metres.
    limit: Vec<f32>,
    /// Per free vertex: its spring's stiffness, s⁻².
    stiffness: Vec<f32>,
    /// The mesh's damping, s⁻¹.
    damping: f32,
    /// Minimum steps per second for stability even on very stiff meshes.
    rate: f32,
}

impl Shape {
    /// A mesh's shape of its vertices at rest and each one's limit and
    /// stiffness ([`held`]): those of no limit (or one that is no number)
    /// fixed.
    fn new(
        mesh: usize,
        node: usize,
        rest: Vec<Vertex>,
        held: &[(f32, f32)],
        damping: f32,
    ) -> Shape {
        let free: Vec<u32> = (0..held.len() as u32).filter(|&i| held[i as usize].0 > 0.0).collect();
        let limit = free.iter().map(|&i| held[i as usize].0).collect();
        let stiffness: Vec<_> = free.iter().map(|&i| held[i as usize].1).collect();
        // For a step h the damped spring needs k h² + 2 c h < 4.
        // Keep k h² <= 1.5625 and c h <= 1 even for extreme models.
        let strongest = stiffness.iter().copied().fold(0.0, f32::max);
        let rate = damping.max(strongest.sqrt() * 0.8);
        Shape { mesh, node, rest, free, limit, stiffness, damping, rate }
    }
}

#[derive(Debug, Clone)]
struct DanglyMesh {
    shape: Arc<Shape>,
    /// Positions and velocities in the space simulated; empty until the first update.
    pos: Vec<Vec3>,
    vel: Vec<Vec3>,
    /// Anchor positions in that same space.
    anchors: Vec<Vec3>,
    /// Every vertex on its anchor and still.
    still: bool,
    /// Some vertex further than [`SHOWN`] from its anchor: drawn where it
    /// is ([`Dangly::apply`] writes it; else as the model has it).
    shown: bool,
}

impl DanglyMesh {
    fn new(shape: Shape) -> DanglyMesh {
        let shape = Arc::new(shape);
        let (pos, vel, anchors) = (Vec::new(), Vec::new(), Vec::new());
        DanglyMesh { shape, pos, vel, anchors, still: true, shown: false }
    }
}

impl Dangly {
    /// The dangly meshes of `model` (none that are locked or fixed).
    pub fn new(model: &GpuModel) -> Dangly {
        let mut meshes = Vec::new();
        for i in 0..model.meshes.len() {
            let Some(m) = model.mesh_data(i) else { continue };
            let MeshExtra::Dangly(d) = &m.extra else { continue };
            if !simulated(d) {
                continue;
            }
            // (As uploaded: a copy's, on a mirrored seam, its original's.)
            let up = uploaded(m);
            let each: Vec<(f32, f32)> = up
                .originals
                .iter()
                .map(|&v| {
                    let c = m.source.get(v as usize).and_then(|&s| d.constraints.get(s as usize));
                    held(d, c.copied().unwrap_or(0.0))
                })
                .collect();
            let shape = Shape::new(i, model.meshes[i].node, up.vertices, &each, DAMPING * d.period);
            // (None that may stray: fixed.)
            if !shape.free.is_empty() {
                meshes.push(DanglyMesh::new(shape));
            }
        }
        Dangly { meshes }
    }

    pub fn is_empty(&self) -> bool {
        self.meshes.is_empty()
    }

    /// Advances one frame of `dt` seconds with the model at `pose` (model space) and
    /// `transform` (the space simulated in: the model's own, as the
    /// client's, is the identity), pushed by `wind` (m/s², in that space).
    pub fn update(&mut self, dt: f32, pose: &[Mat4], transform: Mat4, wind: Vec3) {
        // Paused, invalid or backward time must not start a new step.
        let dt = if dt.is_finite() && dt > 0.0 { dt.clamp(SHORTEST, LONGEST) } else { 0.0 };
        for d in &mut self.meshes {
            let shape = &*d.shape;
            let world = transform * pose.get(shape.node).copied().unwrap_or(Mat4::IDENTITY);
            d.anchors.clear();
            let rest = |i: &u32| Vec3::from(shape.rest[*i as usize].pos);
            d.anchors.extend(shape.free.iter().map(|i| world.transform_point3(rest(i))));
            if d.pos.len() != d.anchors.len() {
                d.pos.clear();
                d.pos.extend_from_slice(&d.anchors);
                d.vel.clear();
                d.vel.resize(d.anchors.len(), Vec3::ZERO);
                (d.still, d.shown) = (true, false);
                continue;
            }
            // One step for the test strips, at most four for any mesh.
            let steps = (dt * shape.rate).ceil().max(1.0) as usize;
            let h = dt / steps as f32;
            let keep = 1.0 - shape.damping * h;
            let (mut still, mut far) = (true, 0.0f32);
            let each = d.anchors.iter().zip(&shape.limit).zip(&shape.stiffness);
            for ((p, v), ((&a, &limit), &k)) in d.pos.iter_mut().zip(&mut d.vel).zip(each) {
                for _ in 0..steps {
                    *v = *v * keep + (wind - k * (*p - a)) * h;
                    *p += *v * h;
                }
                // (A vertex that is nowhere, its wind or its mesh having
                // been for a frame, is back at its anchor: it never came
                // back by itself, and the mesh was gone.)
                if !(p.is_finite() && v.is_finite()) {
                    (*p, *v) = (a, Vec3::ZERO);
                    continue;
                }
                // The client's constrained strips stay at the limit for
                // several frames. Bound the position but keep the speed.
                let offset = *p - a;
                if offset.length() > limit {
                    *p = a + offset.normalize() * limit;
                }
                // (At rest on its anchor: put there, so that it is drawn
                // as the model has it.)
                let off = p.distance(a);
                if v.length() <= REST && off <= ON {
                    (*p, *v) = (a, Vec3::ZERO);
                } else {
                    still = false;
                    far = far.max(off);
                }
            }
            d.still = still;
            d.shown = !still && far > SHOWN;
        }
    }

    /// Forgets where the vertices are: from the next update they start on
    /// their anchors, still (an object out of sight, or moved far at once).
    pub fn settle(&mut self) {
        for d in &mut self.meshes {
            (d.still, d.shown, d.pos, d.vel) = (true, false, Vec::new(), Vec::new());
        }
    }

    /// Whether any mesh is drawn swung: some vertex further than
    /// [`SHOWN`] from its anchor, what [`Dangly::apply`] writes.
    pub fn swung(&self) -> bool {
        self.meshes.iter().any(|d| d.shown)
    }

    /// Whether any vertex is still moving.
    pub fn moving(&self) -> bool {
        self.meshes.iter().any(|d| d.vel.iter().any(|v| v.length() > REST))
    }

    /// Writes the meshes' current vertices (in their own space) into
    /// `state`, for the same `pose` and `transform` as the last update.
    /// A mesh at rest on its anchors is left as the model has it.
    pub fn apply(&self, state: &mut MeshState, pose: &[Mat4], transform: Mat4) {
        for d in &self.meshes {
            let shape = &*d.shape;
            let Some(out) = state.meshes.get_mut(shape.mesh) else { continue };
            if !d.shown || d.pos.len() != shape.free.len() {
                continue;
            }
            let world = transform * pose.get(shape.node).copied().unwrap_or(Mat4::IDENTITY);
            let to_local = world.inverse();
            let buf = out.vertices.get_or_insert_with(|| Vec::with_capacity(shape.rest.len()));
            buf.clear();
            buf.extend_from_slice(&shape.rest);
            for (&i, p) in shape.free.iter().zip(&d.pos) {
                buf[i as usize].pos = to_local.transform_point3(*p).to_array();
            }
        }
    }

    /// The largest distance of a vertex from its anchor at the last
    /// update, metres.
    pub fn last_offset(&self) -> f32 {
        let each = self.meshes.iter().flat_map(|d| d.pos.iter().zip(&d.anchors));
        each.map(|(p, a)| p.distance(*a)).fold(0.0, f32::max)
    }

    /// The largest distance of a vertex from its anchor, metres.
    pub fn max_offset(&self, pose: &[Mat4], transform: Mat4) -> f32 {
        let mut max = 0.0f32;
        for d in &self.meshes {
            let world = transform * pose.get(d.shape.node).copied().unwrap_or(Mat4::IDENTITY);
            for (&i, p) in d.shape.free.iter().zip(&d.pos) {
                let v = Vec3::from(d.shape.rest[i as usize].pos);
                max = max.max(world.transform_point3(v).distance(*p));
            }
        }
        max
    }
}

/// Whether a dangly mesh is simulated: its period above 0 and below 60
/// (from 60 up the game locks the mesh), its tightness above 0 (a
/// spring), with somewhere to stray to, and its values numbers (a
/// `period nan` passed for one below 60, and every vertex was nowhere
/// from the second update on).
fn simulated(d: &mg_mdl::Dangly) -> bool {
    d.period > 0.0
        && d.period < 60.0
        && d.displacement > 0.0
        && d.displacement.is_finite()
        && d.tightness > 0.0
        && d.tightness.is_finite()
}

/// How a vertex of constraint `c` is held: how far it may stray
/// (metres; 0 fixed, as are 0 and 255 and above, and one that is no
/// number) and its spring's stiffness (s⁻², at most [`STIFFEST`]²).
fn held(d: &mg_mdl::Dangly, c: f32) -> (f32, f32) {
    if !(c > 0.0 && c < 255.0) {
        return (0.0, 0.0);
    }
    let stiffness = (STIFFNESS * d.tightness * c / 127.5).min(STIFFEST * STIFFEST);
    (d.displacement * (1.0 - c / 255.0), stiffness)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mesh(limit: Vec<f32>) -> DanglyMesh {
        let rest = limit
            .iter()
            .enumerate()
            .map(|(i, _)| Vertex {
                pos: [i as f32, 0.0, 0.0],
                normal: [0.0, 0.0, 1.0],
                uv: [0.0; 2],
                tangent: [0.0; 4],
                color: [255; 4],
                uv1: [0.0; 2],
                uv2: [0.0; 2],
                uv3: [0.0; 2],
            })
            .collect();
        let held: Vec<(f32, f32)> = limit.iter().map(|&l| (l, 64.0)).collect();
        DanglyMesh::new(Shape::new(0, 0, rest, &held, 4.8))
    }

    #[test]
    fn vertices_lag_stay_within_limits_and_settle() {
        let mut d = Dangly { meshes: vec![mesh(vec![0.0, 0.05, 0.1])] };
        let pose = [Mat4::IDENTITY];
        let at = |x: f32| Mat4::from_translation(Vec3::new(0.0, x, 0.0));
        d.update(0.0, &pose, at(0.0), Vec3::ZERO);
        // A sudden move: the free vertices lag behind, the fixed one follows.
        d.update(1.0 / 60.0, &pose, at(1.0), Vec3::ZERO);
        let m = &d.meshes[0];
        assert_eq!(m.shape.free, [1, 2], "the fixed one is not simulated");
        assert!(m.pos[0].y < 1.0 && m.pos[1].y < 1.0);
        for ((p, &i), limit) in m.pos.iter().zip(&m.shape.free).zip(&m.shape.limit) {
            let anchor = Vec3::from(m.shape.rest[i as usize].pos) + Vec3::Y;
            assert!(p.distance(anchor) <= limit + 1e-5);
        }
        // Drawn: the fixed one where the model has it, the others swung.
        let mut state = MeshState { meshes: vec![Default::default()] };
        d.apply(&mut state, &pose, at(1.0));
        let drawn = state.meshes[0].vertices.as_ref().expect("swung");
        assert_eq!(drawn[0].pos, [0.0, 0.0, 0.0]);
        assert!(drawn[1].pos[1] < 0.0 && drawn[2].pos[1] < 0.0, "{drawn:?}");
        assert!(d.moving());
        // Held still, they come back to rest.
        for _ in 0..600 {
            d.update(1.0 / 60.0, &pose, at(1.0), Vec3::ZERO);
        }
        assert!(!d.moving());
        assert!(d.max_offset(&pose, at(1.0)) < 1e-3);
    }

    /// A long step at a period near 60 (a minute away from the window, by
    /// a caller that caps nothing) leaves every vertex somewhere, within
    /// its limit; a vertex made nowhere (a wind that is no number, for a
    /// frame) is back at its anchor at the next update; and a mesh whose
    /// values are no numbers is not simulated.
    #[test]
    fn a_long_step_or_a_value_that_is_no_number_loses_no_vertex() {
        let pose = [Mat4::IDENTITY];
        let at = |x: f32| Mat4::from_translation(Vec3::new(0.0, x, 0.0));
        let limits = [0.0, 0.05, 0.1, f32::NAN];
        let rest = mesh(limits.to_vec()).shape.rest.clone();
        let held = limits.map(|l| (l, STIFFEST * STIFFEST));
        let stiff = DanglyMesh::new(Shape::new(0, 0, rest, &held, DAMPING * 59.99));
        let mut d = Dangly { meshes: vec![stiff] };
        d.update(0.0, &pose, at(0.0), Vec3::ZERO);
        for step in [60.0, 8.0, f32::INFINITY, f32::NAN, -1.0, 60.0] {
            d.update(step, &pose, at(1.0), Vec3::new(0.0, 0.0, 3.0));
            let m = &d.meshes[0];
            // (A limit that is no number: fixed, not simulated.)
            assert_eq!(m.shape.free, [1, 2]);
            for ((p, &i), limit) in m.pos.iter().zip(&m.shape.free).zip(&m.shape.limit) {
                let anchor = Vec3::from(m.shape.rest[i as usize].pos) + Vec3::Y;
                assert!(p.is_finite() && p.distance(anchor) <= limit + 1e-4, "{step}: {p}");
            }
            assert!(m.vel.iter().all(|v| v.is_finite()), "{step}");
        }
        // A wind that is no number for a frame.
        d.update(1.0 / 60.0, &pose, at(1.0), Vec3::NAN);
        d.update(1.0 / 60.0, &pose, at(1.0), Vec3::ZERO);
        assert!(d.meshes[0].pos.iter().all(|p| p.is_finite()));
        for _ in 0..600 {
            d.update(1.0 / 60.0, &pose, at(1.0), Vec3::ZERO);
        }
        assert!(!d.moving() && d.max_offset(&pose, at(1.0)) < 1e-3);
        // What is simulated: numbers alone, with a spring.
        let dangly = |period: f32, displacement: f32, tightness: f32| {
            simulated(&mg_mdl::Dangly { constraints: vec![128.0], displacement, tightness, period })
        };
        assert!(dangly(8.0, 1.0, 3.0));
        for (period, displacement, tightness) in [
            (8.0, 1.0, 0.0),
            (f32::NAN, 1.0, 3.0),
            (60.0, 1.0, 3.0),
            (0.0, 1.0, 3.0),
            (f32::INFINITY, 1.0, 3.0),
            (8.0, f32::NAN, 3.0),
            (8.0, f32::INFINITY, 3.0),
            (8.0, 0.0, 3.0),
            (8.0, 1.0, f32::NAN),
            (8.0, 1.0, f32::INFINITY),
        ] {
            assert!(!dangly(period, displacement, tightness), "{period} {displacement}");
        }
    }

    /// A constraint holds a vertex: it strays at most the displacement ×
    /// (1 − c / 255), and is the stiffer the higher it is; 0, 255 and
    /// above, and one that is no number are fixed (the client's limits
    /// probes: `u0` and `u255` never moved).
    #[test]
    fn a_constraint_holds_and_stiffens_its_vertex() {
        let d = mg_mdl::Dangly {
            constraints: Vec::new(),
            displacement: 0.5,
            tightness: 2.0,
            period: 4.0,
        };
        for c in [0.0, -8.0, 255.0, 300.0, f32::NAN] {
            assert_eq!(held(&d, c), (0.0, 0.0), "{c}");
        }
        let (l64, k64) = held(&d, 64.0);
        let (l192, k192) = held(&d, 192.0);
        assert!(
            (l64 - 0.5 * 191.0 / 255.0).abs() < 1e-6 && (l192 - 0.5 * 63.0 / 255.0).abs() < 1e-6
        );
        assert!((k192 / k64 - 3.0).abs() < 1e-5);
        assert!((held(&d, 127.5).1 - STIFFNESS * 2.0).abs() < 1e-3);
        let tight = mg_mdl::Dangly { tightness: 1e6, ..d };
        assert_eq!(held(&tight, 200.0).1, STIFFEST * STIFFEST);
    }

    /// Read the marker and the strip's center at each present. Coordinates
    /// are red bytes, one unit 1/255 m. The marker stays at 89 after the ramp.
    /// Linux client, reading_dangly_strips and reading_dangly_limits, 60 Hz.
    #[test]
    fn a_step_swings_as_the_client_s_does() {
        let check = |c, displacement, period, start, ramp: [u8; 3], row: &[u8]| {
            let d =
                mg_mdl::Dangly { constraints: Vec::new(), displacement, tightness: 2.0, period };
            let rest = mesh(vec![1.0]).shape.rest.clone();
            let shape = Shape::new(0, 0, rest, &[held(&d, c)], DAMPING * period);
            let mut swing = Dangly { meshes: vec![DanglyMesh::new(shape)] };
            let at = |x: u8| Mat4::from_translation(Vec3::X * (f32::from(x) / 255.0));
            swing.update(0.0, &[], at(start), Vec3::ZERO);
            for (i, &expected) in row.iter().enumerate() {
                swing.update(1.0 / 60.0, &[], at(ramp[i.min(2)]), Vec3::ZERO);
                let x = swing.meshes[0].pos[0].x * 255.0;
                assert!(
                    (x - f32::from(expected)).abs() <= 3.0,
                    "c {c} period {period}, frame {i}: {x} against {expected}"
                );
            }
        };
        check(
            127.5,
            1.0,
            4.0,
            166,
            [159, 122, 89],
            &[
                165, 164, 159, 153, 145, 136, 126, 115, 105, 95, 86, 78, 72, 66, 62, 59, 58, 58,
                59, 61, 64, 67, 71, 75, 80, 84, 88, 91, 95, 97, 99, 101, 102,
            ],
        );
        check(
            127.5,
            1.0,
            2.0,
            166,
            [159, 122, 89],
            &[
                166, 164, 160, 153, 145, 134, 123, 111, 99, 87, 76, 65, 57, 50, 44, 41, 39, 40, 42,
                45,
            ],
        );
        check(
            192.0,
            0.5,
            4.0,
            242,
            [220, 145, 89],
            &[
                241, 177, 121, 110, 99, 89, 79, 72, 66, 61, 59, 59, 60, 63, 66, 71, 76, 81, 87, 92,
                96, 99,
            ],
        );
    }

    #[test]
    fn only_positive_frames_take_a_step_and_the_step_is_bounded() {
        let advance = |dt| {
            let mut d = Dangly { meshes: vec![mesh(vec![1.0])] };
            d.update(0.0, &[], Mat4::IDENTITY, Vec3::ZERO);
            d.update(dt, &[], Mat4::from_translation(Vec3::X * 0.3), Vec3::ZERO);
            (d.meshes[0].pos[0], d.meshes[0].vel[0])
        };
        for dt in [f32::INFINITY, f32::NAN, -1.0, 0.0] {
            assert_eq!(advance(dt), (Vec3::ZERO, Vec3::ZERO));
        }
        assert_eq!(advance(0.001), advance(0.0128));
        assert_eq!(advance(2.0), advance(0.0347));
        assert_ne!(advance(0.001), advance(1.0 / 60.0));
    }

    #[test]
    fn a_vertex_at_its_limit_does_not_reverse_at_once() {
        let mut d = Dangly { meshes: vec![mesh(vec![0.01])] };
        d.update(0.0, &[], Mat4::IDENTITY, Vec3::ZERO);
        d.update(0.03, &[], Mat4::IDENTITY, Vec3::X * 20.0);
        let v = d.meshes[0].vel[0].x;
        assert!(v > 0.0);
        d.update(0.03, &[], Mat4::IDENTITY, Vec3::ZERO);
        assert!((d.last_offset() - 0.01).abs() < 1e-6);
        assert!((0.0..v).contains(&d.meshes[0].vel[0].x));
        for _ in 0..50 {
            d.update(0.03, &[], Mat4::IDENTITY, Vec3::ZERO);
        }
        assert!(d.last_offset() < 0.005);
    }
}
