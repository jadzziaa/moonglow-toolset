//! The ground walkmesh on screen. Tiles of one model share its faces.
//! Within each tile, project a shared corner once, even while turning.
use std::{collections::HashMap, sync::Arc};

use egui::{Color32, Mesh, Pos2};
use glam::{Mat4, Vec3};
use mg_area::walk::Walkmesh;

use super::{AreaView, NearDepth, OverlayKey, Projector, beside, face_on_screen, fan};

const LIFT: Vec3 = Vec3::new(0.0, 0.0, 0.03);

#[derive(Debug)]
pub(super) struct Overlay {
    pub(super) key: OverlayKey,
    pub(super) mesh: Arc<Mesh>,
    tiles: Vec<(usize, Mat4)>,
    models: Vec<Model>,
}

#[derive(Debug)]
struct Model {
    bounds: [Vec3; 8],
    points: Vec<(Vec3, Color32)>,
    faces: Vec<[u32; 3]>,
}

impl Model {
    fn new(w: &Walkmesh, walkable: &[bool]) -> Self {
        let walk = Color32::from_rgba_unmultiplied(60, 200, 80, 70);
        let wall = Color32::from_rgba_unmultiplied(220, 60, 60, 70);
        let bounds = mg_render::box_corners(w.min + LIFT, w.max + LIFT);
        let mut points = Vec::new();
        let mut index = HashMap::new();
        let mut faces = Vec::with_capacity(w.faces.len());
        for f in &w.faces {
            // Keep both colors where a wall and the ground meet. Compare
            // exact coordinates, so even the thinnest face survives.
            let on = walkable.get(f.material as usize).copied().unwrap_or(false);
            faces.push(f.corners.map(|p| {
                let key = (p.to_array().map(f32::to_bits), on);
                *index.entry(key).or_insert_with(|| {
                    let id = points.len() as u32;
                    points.push((p, if on { walk } else { wall }));
                    id
                })
            }));
        }
        Self { bounds, points, faces }
    }
}

impl Overlay {
    pub(super) fn new<'a>(
        key: OverlayKey,
        tiles: impl Iterator<Item = (&'a Walkmesh, Mat4)>,
        walkable: &[bool],
    ) -> Self {
        // The identities last only as long as the borrow of the ground.
        let mut unique = HashMap::new();
        let mut models = Vec::new();
        let tiles = tiles
            .map(|(w, to)| {
                let model = unique.entry(std::ptr::from_ref(w)).or_insert_with(|| {
                    models.push(Model::new(w, walkable));
                    models.len() - 1
                });
                (*model, to)
            })
            .collect();
        Self { key, mesh: Arc::default(), tiles, models }
    }

    pub(super) fn project(&mut self, view: &AreaView, depth: &NearDepth, screen: &Projector) {
        let mesh = match Arc::get_mut(&mut self.mesh) {
            Some(mesh) => {
                mesh.indices.clear();
                mesh.vertices.clear();
                mesh
            }
            None => {
                // A painter may still hold the last picture.
                let mut next = Mesh::default();
                next.vertices.reserve(self.mesh.vertices.len());
                next.indices.reserve(self.mesh.indices.len());
                self.mesh = Arc::new(next);
                Arc::get_mut(&mut self.mesh).unwrap()
            }
        };
        let mut projected = Vec::new();
        for &(id, to) in &self.tiles {
            let model = &self.models[id];
            let front = |p| (depth.of_point(p) >= 0.0).then(|| screen.at(p)).flatten();
            let mut bounds = [Pos2::ZERO; 8];
            if model.bounds.iter().zip(&mut bounds).all(|(&p, out)| {
                let Some(x) = front(to.transform_point3(p)) else { return false };
                *out = x;
                true
            }) && beside(&bounds, view.rect)
            {
                continue;
            }

            // A tile wholly inside the view needs no cuts or missing
            // faces. Its points are in first-use order, so we can take
            // its triangles as they are, offset into this mesh.
            let base = mesh.vertices.len();
            for &(p, color) in &model.points {
                let Some(at) = front(to.transform_point3(p) + LIFT) else { break };
                if !view.rect.contains(at) {
                    break;
                }
                mesh.colored_vertex(at, color);
            }
            if mesh.vertices.len() - base == model.points.len() {
                mesh.indices.extend(model.faces.as_flattened().iter().map(|&i| base as u32 + i));
                continue;
            }
            // Only some of the tile may be visible. Keep just the
            // corners of the faces we draw, cutting at the near plane.
            mesh.vertices.truncate(base);

            projected.clear();
            projected.extend(
                model.points.iter().map(|&(p, _)| (front(to.transform_point3(p) + LIFT), None)),
            );
            for &face in &model.faces {
                let ids = face.map(|i| i as usize);
                let [Some(a), Some(b), Some(c)] = ids.map(|i| projected[i].0) else {
                    // A face crossing the near plane needs new corners.
                    let corners = ids.map(|i| to.transform_point3(model.points[i].0) + LIFT);
                    let (points, n) = face_on_screen(view, depth, screen, corners);
                    if n >= 3 && !beside(&points[..n], view.rect) {
                        fan(mesh, &points[..n], model.points[ids[0]].1);
                    }
                    continue;
                };
                if beside(&[a, b, c], view.rect) {
                    continue;
                }
                let [a, b, c] = ids.map(|i| {
                    let (at, index) = &mut projected[i];
                    *index.get_or_insert_with(|| {
                        let n = mesh.vertices.len() as u32;
                        mesh.colored_vertex(at.unwrap(), model.points[i].1);
                        n
                    })
                });
                mesh.add_triangle(a, b, c);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::f32::consts::FRAC_PI_2;

    use crate::area_view::Orbit;
    use mg_area::walk::WalkFace;
    use mg_core::ResRef;

    use super::*;

    /// Compare individual corners, in draw order, to projecting each
    /// triangle separately. The tiles share a model and one has a turn.
    #[test]
    fn sharing_walkmesh_corners_keeps_clipping_colors_and_order() {
        let mut view = AreaView::new(ResRef::EMPTY);
        view.rect = egui::Rect::from_min_size(egui::pos2(24.0, 32.0), egui::vec2(800.0, 450.0));
        let mut orbit = Orbit { target: Vec3::ZERO, yaw: -FRAC_PI_2, pitch: 0.25, distance: 13.0 };
        view.orbit = Some(orbit);
        let key = OverlayKey::of(&view).unwrap();
        let (a, b, c, d) = (
            Vec3::new(-2., -2., 0.),
            Vec3::new(2., -2., 0.),
            Vec3::new(2., 2., 0.),
            Vec3::new(-2., 2., 0.),
        );
        let wall = Vec3::new(-2., 2., 4.);
        let w = Walkmesh {
            faces: vec![
                WalkFace { corners: [a, b, c], material: 0 },
                WalkFace { corners: [a, c, d], material: 0 },
                WalkFace { corners: [d, c, wall], material: 42 },
            ],
            min: a,
            max: Vec3::new(2., 2., 4.),
        };
        let tiles = [
            (&w, Mat4::IDENTITY),
            (&w, Mat4::from_translation(Vec3::new(4., 0., 0.)) * Mat4::from_rotation_z(FRAC_PI_2)),
            (&w, Mat4::from_translation(Vec3::new(0., -13., 0.))),
            (&w, Mat4::from_translation(Vec3::new(1000., 0., 0.))),
        ];
        let mut overlay = Overlay::new(key, tiles.into_iter(), &[true]);
        assert_eq!(overlay.models.len(), 1);
        assert_eq!(overlay.models[0].points.len(), 7);
        let mut held = None;
        let mut cut = false;
        let mut shared = false;
        for i in 0..=24 {
            orbit.yaw = -FRAC_PI_2 + i as f32 * 0.23;
            view.orbit = Some(orbit);
            let depth = NearDepth::of(&view.camera().unwrap());
            let screen = view.projector().unwrap();
            let mut expected = Mesh::default();
            for (w, to) in tiles {
                for f in &w.faces {
                    let corners = f.corners.map(|p| to.transform_point3(p) + LIFT);
                    let (points, n) = face_on_screen(&view, &depth, &screen, corners);
                    cut |= n == 4;
                    if n < 3 || beside(&points[..n], view.rect) {
                        continue;
                    }
                    let color = if f.material == 0 {
                        Color32::from_rgba_unmultiplied(60, 200, 80, 70)
                    } else {
                        Color32::from_rgba_unmultiplied(220, 60, 60, 70)
                    };
                    fan(&mut expected, &points[..n], color);
                }
            }
            overlay.project(&view, &depth, &screen);
            let actual = &overlay.mesh;
            assert_eq!(actual.indices.len(), expected.indices.len());
            for (&a, &b) in actual.indices.iter().zip(&expected.indices) {
                assert_eq!(actual.vertices[a as usize], expected.vertices[b as usize]);
            }
            shared |= actual.vertices.len() < expected.vertices.len();
            if i == 0 {
                held = Some((actual.clone(), actual.vertices.clone()))
            }
        }
        assert!(cut && shared);
        let (first, vertices) = held.unwrap();
        assert_eq!(first.vertices, vertices);
    }

    #[test]
    fn a_tile_crossing_the_view_keeps_only_the_visible_faces() {
        let mut view = AreaView::new(ResRef::EMPTY);
        view.rect = egui::Rect::from_min_size(egui::pos2(11., 7.), egui::vec2(900., 600.));
        let orbit = Orbit { target: Vec3::ZERO, yaw: -FRAC_PI_2, pitch: 1.2, distance: 25.0 };
        view.orbit = Some(orbit);
        let key = OverlayKey::of(&view).unwrap();
        let depth = NearDepth::of(&view.camera().unwrap());
        let screen = view.projector().unwrap();
        let face = |x: f32, material| WalkFace {
            corners: [Vec3::new(x, 0., 0.), Vec3::new(x + 0.5, 0., 0.), Vec3::new(x, 1., 0.)],
            material,
        };
        let w = Walkmesh {
            faces: vec![face(-2., 0), face(2., 1), face(-2., 1), face(-2., 0)],
            min: Vec3::new(-2., 0., 0.),
            max: Vec3::new(2.5, 1., 0.),
        };
        // Put a complete tile on either side of a partial one. The
        // first face of that tile is in view and the second is outside.
        let mut edge = w.clone();
        edge.faces[1] = face(1000., 1);
        edge.max.x = 1000.5;
        let tiles = [
            (&w, Mat4::IDENTITY),
            (&edge, Mat4::IDENTITY),
            (&w, Mat4::from_translation(Vec3::Y * 2.)),
        ];
        let mut overlay = Overlay::new(key, tiles.into_iter(), &[true, false]);
        overlay.project(&view, &depth, &screen);
        let mesh = &overlay.mesh;
        // At each copy the same face in the other color needs separate
        // vertices. The repeat in the original color shares all three.
        assert_eq!(mesh.vertices.len(), 9 + 6 + 9);
        assert_eq!(mesh.indices.len(), 3 * (4 + 3 + 4));
        for (offset, first, n) in [(0, 0, 9), (12, 9, 6), (21, 15, 9)] {
            let batch = &mesh.indices[offset..offset + n + 3];
            assert!(batch[..n].iter().copied().eq(first as u32..(first + n) as u32));
            assert_eq!(&batch[..3], &batch[n..]);
            assert_ne!(mesh.vertices[first].color, mesh.vertices[first + n - 1].color);
        }
    }
}
