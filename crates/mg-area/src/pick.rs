//! Finding what is under the pointer: rays from the camera through the
//! view, against objects' boxes and triggers' and encounters' outlines.

use glam::{Mat4, Vec2, Vec3};
use mg_render::Camera;

use crate::{AreaModel, AreaObject, ObjectKind};

/// One object as it stood at [`crate::AreaScene::prepare_pick_live`].
/// Its pose and placement stay fixed for all rays in a pick.
#[derive(Debug)]
pub struct LivePick<'a> {
    pub(crate) inverse: Mat4,
    pub(crate) static_placeable: bool,
    pub(crate) model: mg_preview::compose::PreparedPick<'a>,
}

impl LivePick<'_> {
    /// The model's box in object space.
    pub fn bounds(&self) -> (Vec3, Vec3) {
        self.model.bounds()
    }

    /// How far along this world-space ray the object is. Tests the box first.
    pub fn ray_hit(&self, ray: &Ray) -> Option<f32> {
        self.ray_hit_visible(ray, None)
    }

    /// Pick through the same opening as [`crate::AreaScene::ray_hit_visible`].
    /// You can reuse this pose for views with different openings.
    pub fn ray_hit_visible(
        &self,
        ray: &Ray,
        cutaway: Option<&mg_render::ProjectedCutaway>,
    ) -> Option<f32> {
        let local = ray.transformed(self.inverse);
        let keep = ray.visible_hits(self.static_placeable, cutaway);
        self.model.ray_hit_where(local.origin, local.dir, keep)
    }
}

/// A ray from `origin` along `dir` (unit length).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ray {
    pub origin: Vec3,
    pub dir: Vec3,
}

impl Ray {
    /// Skip cut faces when picking a static placeable. A farther face
    /// of the same object can still take the hit.
    pub(crate) fn visible_hits<'a>(
        &'a self,
        eligible: bool,
        cutaway: Option<&'a mg_render::ProjectedCutaway>,
    ) -> impl Fn(f32) -> bool + 'a {
        let hole = cutaway.filter(|_| eligible);
        move |t| hole.is_none_or(|c| !c.cuts(self.at(t)))
    }

    /// The ray through a point of the view: `at` from (0, 0) at the
    /// top-left to (1, 1) at the bottom-right; `aspect` is width / height.
    pub fn from_screen(camera: &Camera, aspect: f32, at: Vec2) -> Ray {
        let inverse = (camera.projection(aspect) * camera.view()).inverse();
        let ndc = Vec2::new(at.x * 2.0 - 1.0, 1.0 - at.y * 2.0);
        let near = inverse.project_point3(ndc.extend(0.0));
        let far = inverse.project_point3(ndc.extend(1.0));
        Ray { origin: near, dir: (far - near).normalize_or(Vec3::NEG_Z) }
    }

    pub fn at(&self, t: f32) -> Vec3 {
        self.origin + self.dir * t
    }

    /// Where the ray crosses the horizontal plane at height `z` (ahead of
    /// its origin).
    pub fn at_height(&self, z: f32) -> Option<Vec3> {
        if self.dir.z.abs() < 1e-6 {
            return None;
        }
        let t = (z - self.origin.z) / self.dir.z;
        (t >= 0.0).then(|| self.at(t))
    }

    /// The distance to a box (`min`, `max` in the space `transform` places),
    /// if the ray meets it.
    pub fn hits_box(&self, min: Vec3, max: Vec3, transform: Mat4) -> Option<f32> {
        let local = self.transformed(transform.inverse());
        mg_preview::compose::ray_box(local.origin, local.dir, min, max)
    }

    // Preserve the ray's parameter even when the object is scaled.
    pub(crate) fn transformed(&self, inverse: Mat4) -> Ray {
        Ray {
            origin: inverse.transform_point3(self.origin),
            dir: inverse.transform_vector3(self.dir),
        }
    }

    /// The distance to a flat outline (at its points' mean height), if the
    /// ray meets it inside.
    pub fn hits_outline(&self, points: &[Vec3]) -> Option<f32> {
        if points.len() < 3 {
            return None;
        }
        let z = points.iter().map(|p| p.z).sum::<f32>() / points.len() as f32;
        let hit = self.at_height(z)?;
        inside(points, hit.truncate()).then(|| (hit - self.origin).length())
    }
}

/// Whether `p` is inside the polygon `points` (in the XY plane; even-odd).
pub fn inside(points: &[Vec3], p: Vec2) -> bool {
    let mut inside = false;
    let mut j = points.len() - 1;
    for i in 0..points.len() {
        let (a, b) = (points[i], points[j]);
        if (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x {
            inside = !inside;
        }
        j = i;
    }
    inside
}

/// Where a point shows in the view (0..1 from the top-left), if it is in
/// front of the camera.
pub fn project(camera: &Camera, aspect: f32, p: Vec3) -> Option<Vec2> {
    project_by(camera.projection(aspect) * camera.view(), camera.near, p)
}

/// [`project`] by the camera's projection times its view, made once for
/// many points (an overlay's thousands each frame), and its near plane.
pub fn project_by(view_projection: Mat4, near: f32, p: Vec3) -> Option<Vec2> {
    let clip = view_projection * p.extend(1.0);
    // (Nearer than the near plane is not in the picture either; and a
    // point a hair in front of the eye would land far off the screen: a
    // walkmesh's face with such a corner was a streak across the view.)
    if clip.w < near.max(1e-6) {
        return None;
    }
    let ndc = clip.truncate() / clip.w;
    Some(Vec2::new((ndc.x + 1.0) * 0.5, (1.0 - ndc.y) * 0.5))
}

/// How far `p` is from the eye along the view.
pub fn depth(camera: &Camera, p: Vec3) -> f32 {
    let to_target = camera.target - camera.eye;
    (p - camera.eye).dot(to_target / to_target.length().max(1e-6))
}

/// Where [`clip_polygon`] and [`clip_segment`] cut for a depth of `least`:
/// a millimeter and a thousandth beyond it. Cut exactly at the near plane,
/// a cut end fell on either side of it by rounding (the depth and the
/// projection's w are worked out apart), and [`project_by`] refuses what
/// is nearer: a box's uprights came and went as it moved a hair.
fn cut_depth(least: f32) -> f32 {
    least + least.abs() * 1e-3 + 1e-3
}

/// The part of a flat polygon that is `least` or further from the eye
/// along the view (its corners in order; fewer than three: nothing of it
/// is). Projected whole, a polygon with a corner behind the eye can't be
/// drawn, and one with a corner beside it is a streak.
pub fn clip_polygon(camera: &Camera, corners: &[Vec3], least: f32) -> Vec<Vec3> {
    let least = cut_depth(least);
    let mut out = Vec::with_capacity(corners.len() + 1);
    for (i, a) in corners.iter().enumerate() {
        let b = corners[(i + 1) % corners.len()];
        let (da, db) = (depth(camera, *a) - least, depth(camera, b) - least);
        if da >= 0.0 {
            out.push(*a);
        }
        if (da >= 0.0) != (db >= 0.0) {
            out.push(*a + (b - *a) * (da / (da - db)));
        }
    }
    if out.len() < 3 { Vec::new() } else { out }
}

/// The part of the line from `a` to `b` that is `least` or further from
/// the eye along the view.
pub fn clip_segment(camera: &Camera, a: Vec3, b: Vec3, least: f32) -> Option<(Vec3, Vec3)> {
    let least = cut_depth(least);
    let (da, db) = (depth(camera, a) - least, depth(camera, b) - least);
    let cut = || a + (b - a) * (da / (da - db));
    match (da >= 0.0, db >= 0.0) {
        (true, true) => Some((a, b)),
        (true, false) => Some((a, cut())),
        (false, true) => Some((cut(), b)),
        (false, false) => None,
    }
}

/// The box drawn and picked for an object without a model: sounds,
/// waypoints without a flag, and objects whose appearance cannot be shown.
pub fn marker_bounds(kind: ObjectKind) -> (Vec3, Vec3) {
    match kind {
        ObjectKind::Waypoint => (Vec3::new(-0.3, -0.3, 0.0), Vec3::new(0.3, 0.3, 1.8)),
        ObjectKind::Sound => (Vec3::new(-0.4, -0.4, 0.0), Vec3::new(0.4, 0.4, 0.8)),
        _ => (Vec3::new(-0.5, -0.5, 0.0), Vec3::new(0.5, 0.5, 1.0)),
    }
}

/// The nearest object `ray` meets: objects by their boxes (`bounds` gives
/// object `i`'s, in its own space), triggers and encounters by their
/// outlines. Only objects `pickable` takes count: one it leaves (hidden,
/// locked) is passed by, and the click reaches what is behind it.
///
/// An object with a model is picked by the model itself where `model`
/// tells (how far along the ray it meets object `i`'s triangles;
/// `Some(None)`: the ray passes them; `None`: by its box): a click through
/// the empty part of a wide box reaches what is behind it, a trigger on
/// the ground under an arch. Where the ray meets nothing so, the nearest
/// box is taken after all, so that a thin thing can still be clicked
/// beside.
fn collect_hits<'a>(
    area: &'a AreaModel,
    ray: &'a Ray,
    bounds: &'a dyn Fn(usize) -> (Vec3, Vec3),
    model: &'a dyn Fn(usize) -> Option<Option<f32>>,
    pickable: &'a dyn Fn(&AreaObject) -> bool,
) -> impl Iterator<Item = (usize, Hit)> + 'a {
    area.objects.iter().enumerate().filter(|(_, o)| pickable(o)).filter_map(|(i, o)| {
        if o.kind.has_outline() {
            // Outlines lie on the ground: whatever stands on them is nearer.
            return ray.hits_outline(&o.outline).map(|t| (i, Hit::Met(t)));
        }
        let (min, max) = bounds(i);
        let boxed = ray.hits_box(min, max, o.model_transform())?;
        Some((
            i,
            match model(i) {
                None => Hit::Met(boxed),
                Some(Some(t)) => Hit::Met(t),
                Some(None) => Hit::Beside(boxed),
            },
        ))
    })
}

pub fn pick_precisely(
    area: &AreaModel,
    ray: &Ray,
    bounds: &dyn Fn(usize) -> (Vec3, Vec3),
    model: &dyn Fn(usize) -> Option<Option<f32>>,
    pickable: &dyn Fn(&AreaObject) -> bool,
) -> Option<usize> {
    nearest(collect_hits(area, ray, bounds, model, pickable))
}

/// Returns all objects `ray` meets in pick priority order (nearest hit first;
/// if any model, marker, or outline itself is met, boxes passed through
/// without meeting a model are excluded).
pub fn pick_all_precisely(
    area: &AreaModel,
    ray: &Ray,
    bounds: &dyn Fn(usize) -> (Vec3, Vec3),
    model: &dyn Fn(usize) -> Option<Option<f32>>,
    pickable: &dyn Fn(&AreaObject) -> bool,
) -> Vec<usize> {
    let mut met: Vec<(f32, usize)> = Vec::new();
    let mut beside: Vec<(f32, usize)> = Vec::new();
    for (i, hit) in collect_hits(area, ray, bounds, model, pickable) {
        match hit {
            Hit::Met(t) => met.push((t, i)),
            Hit::Beside(t) => beside.push((t, i)),
        }
    }
    let out = if !met.is_empty() { &mut met } else { &mut beside };
    out.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    out.iter().map(|&(_, i)| i).collect()
}

/// How a ray meets an object, and how far along.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Hit {
    /// It meets the object itself: its model, its outline, a marker's box.
    Met(f32),
    /// It passes through the box of an object whose model it misses.
    Beside(f32),
}

/// The object picked among those a ray meets: the nearest it meets itself,
/// else the nearest whose box it passes through.
fn nearest(hits: impl Iterator<Item = (usize, Hit)>) -> Option<usize> {
    let mut met: Option<(f32, usize)> = None;
    let mut beside: Option<(f32, usize)> = None;
    for (i, hit) in hits {
        let (best, t) = match hit {
            Hit::Met(t) => (&mut met, t),
            Hit::Beside(t) => (&mut beside, t),
        };
        if best.is_none_or(|(b, _)| t < b) {
            *best = Some((t, i));
        }
    }
    met.or(beside).map(|(_, i)| i)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: Vec3, b: Vec3) -> bool {
        (a - b).abs().max_element() < 1e-3
    }

    /// A point beside the eye, a hair in front of its plane, is not in
    /// the view: projected, it lay thousands of screens away, and an
    /// overlay's face with such a corner was a streak across the picture.
    #[test]
    fn a_point_nearer_than_the_near_plane_is_not_projected() {
        let camera = Camera::orbit(Vec3::new(10.0, 20.0, 0.0), 30.0, 0.7, 0.9);
        let forward = (camera.target - camera.eye).normalize();
        let side = forward.cross(Vec3::Z).normalize();
        let beside = |ahead: f32| camera.eye + forward * ahead + side * 2.0;
        assert_eq!(project(&camera, 1.5, beside(camera.near * 0.01)), None);
        assert_eq!(project(&camera, 1.5, beside(-1.0)), None);
        let seen = project(&camera, 1.5, beside(camera.near * 4.0 + 4.0)).unwrap();
        assert!(seen.abs().max_element() < 4.0, "{seen}");
    }

    /// A face is cut where it passes behind the camera's near plane (it
    /// stays in its plane), and so is a line; one wholly behind is gone,
    /// one wholly in front as it was.
    #[test]
    fn faces_and_lines_are_cut_at_a_depth() {
        let camera = Camera::orbit(Vec3::new(10.0, 20.0, 0.0), 11.4, 0.7, 0.14);
        let forward = (camera.target - camera.eye).normalize();
        let side = forward.cross(Vec3::Z).normalize();
        let at = |ahead: f32, aside: f32| camera.eye + forward * ahead + side * aside;
        let least = 1.0;
        let small = [at(0.9, 2.0), at(1.3, 1.9), at(1.4, 2.2)];
        let cut = clip_polygon(&camera, &small, least);
        assert_eq!(cut.len(), 4, "a corner cut off: a quadrilateral");
        assert!(cut.iter().all(|p| depth(&camera, *p) >= least - 1e-4));
        let normal = (small[1] - small[0]).cross(small[2] - small[0]).normalize();
        assert!(cut.iter().all(|p| (*p - small[0]).dot(normal).abs() < 1e-3));
        let out_there = [at(6.0, 1.0), at(9.0, -2.0), at(11.4, 0.0)];
        assert!(clip_polygon(&camera, &small, 5.0).is_empty());
        assert_eq!(clip_polygon(&camera, &out_there, least), out_there);
        // A face with a corner behind the eye shows what is in front.
        let behind = [at(-2.0, 0.0), at(3.0, 1.0), at(3.0, -1.0)];
        let shown = clip_polygon(&camera, &behind, camera.near);
        assert_eq!(shown.len(), 4);
        assert!(shown.iter().all(|p| project(&camera, 2.0, *p).is_some()));
        let (a, b) = clip_segment(&camera, at(0.5, 0.0), at(6.0, 0.0), least).unwrap();
        // (A hair beyond it: `cut_depth`.)
        let beyond = depth(&camera, a) - least;
        assert!(beyond > 0.0 && beyond < 3e-3 && b == at(6.0, 0.0), "{beyond}");
        assert_eq!(clip_segment(&camera, at(0.2, 0.0), at(0.5, 1.0), least), None);
    }

    /// What a line or face is cut to at the near plane is in the picture:
    /// its cut ends project (`project_by` refuses what is nearer than the
    /// near plane). Cut exactly at it, the cut end fell on either side of
    /// it by rounding, and half the uprights of a tall box seen from below
    /// its top were left out, others not, as the box moved a hair.
    #[test]
    fn what_is_cut_at_the_near_plane_is_in_the_picture() {
        let mut refused = 0;
        let mut cut = 0;
        for (target, distance, pitch) in [
            (Vec3::new(42.0, 75.0, 0.0), 4.0, 0.35),
            (Vec3::new(150.0, 230.0, 1.0), 2.5, 0.5),
            (Vec3::new(8.0, 12.0, 0.0), 9.0, 0.6),
        ] {
            let camera = Camera::orbit(target, distance, 2.4, pitch);
            let matrix = camera.projection(1.33) * camera.view();
            let toward = (camera.target - camera.eye).with_z(0.0).normalize();
            let aside = toward.cross(Vec3::Z);
            for k in 0..400 {
                // A 10.5 m upright from the ground, a step further along each time.
                let foot = camera.eye.with_z(target.z)
                    + toward * (0.6 + k as f32 * 0.0137)
                    + aside * ((k % 17) as f32 * 0.11 - 0.9);
                let top = foot + Vec3::Z * 10.5;
                let corners = [foot, top, top + aside * 0.7];
                for (a, b) in [(foot, top)] {
                    let Some((a, b)) = clip_segment(&camera, a, b, camera.near) else { continue };
                    if depth(&camera, top) < camera.near {
                        cut += 1;
                    }
                    for p in [a, b] {
                        refused += project_by(matrix, camera.near, p).is_none() as usize;
                    }
                }
                for p in clip_polygon(&camera, &corners, camera.near) {
                    refused += project_by(matrix, camera.near, p).is_none() as usize;
                }
            }
        }
        assert!(cut > 300, "the tops behind the eye: {cut}");
        assert_eq!(refused, 0, "cut ends left out of the picture ({cut} lines cut)");
    }

    #[test]
    fn rays_through_the_view_centre_meet_the_target() {
        let camera = Camera::orbit(Vec3::new(10.0, 20.0, 0.0), 30.0, 0.7, 0.9);
        let ray = Ray::from_screen(&camera, 1.5, Vec2::splat(0.5));
        let ground = ray.at_height(0.0).unwrap();
        assert!(close(ground, Vec3::new(10.0, 20.0, 0.0)), "{ground}");
        let back = project(&camera, 1.5, Vec3::new(10.0, 20.0, 0.0)).unwrap();
        assert!((back - Vec2::splat(0.5)).length() < 1e-4);
        // A point projects where its ray starts.
        let p = Vec3::new(14.0, 18.0, 1.0);
        let at = project(&camera, 1.5, p).unwrap();
        let r = Ray::from_screen(&camera, 1.5, at);
        let t = (p - r.origin).dot(r.dir);
        assert!(close(r.at(t), p));
    }

    /// A click through the empty part of a wide box reaches what is behind
    /// it; with nothing behind, the box's object is taken after all.
    #[test]
    fn what_is_met_itself_comes_before_a_box_passed_through() {
        // An arch's box, nearer, missed by its model; a trigger behind it.
        let through = [(0, Hit::Beside(4.0)), (1, Hit::Met(9.0))];
        assert_eq!(nearest(through.into_iter()), Some(1));
        // The arch's own stone, nearer than the trigger.
        let on_it = [(0, Hit::Met(4.5)), (1, Hit::Met(9.0))];
        assert_eq!(nearest(on_it.into_iter()), Some(0));
        // Beside a thin post with nothing behind: the post.
        let beside = [(0, Hit::Beside(4.0)), (2, Hit::Beside(3.0))];
        assert_eq!(nearest(beside.into_iter()), Some(2));
        assert_eq!(nearest(std::iter::empty()), None);
    }

    #[test]
    fn boxes_are_met_in_their_own_space() {
        let ray = Ray { origin: Vec3::new(0.0, 0.0, 10.0), dir: Vec3::NEG_Z };
        let turned = Mat4::from_rotation_z(0.8) * Mat4::from_translation(Vec3::ZERO);
        let t = ray.hits_box(Vec3::new(-1.0, -1.0, 0.0), Vec3::ONE, turned).unwrap();
        assert!((t - 9.0).abs() < 1e-4);
        let aside = Mat4::from_translation(Vec3::new(5.0, 0.0, 0.0));
        assert!(ray.hits_box(-Vec3::ONE, Vec3::ONE, aside).is_none());
        let square = [
            Vec3::new(-1.0, -1.0, 0.0),
            Vec3::new(1.0, -1.0, 0.0),
            Vec3::new(1.0, 1.0, 0.0),
            Vec3::new(-1.0, 1.0, 0.0),
        ];
        assert_eq!(ray.hits_outline(&square), Some(10.0));
        let away = Ray { origin: Vec3::new(3.0, 0.0, 10.0), dir: Vec3::NEG_Z };
        assert!(away.hits_outline(&square).is_none());
    }

    #[test]
    fn overlapping_outlines_are_all_picked_in_deterministic_order() {
        let empty = mg_gff::Struct::new(0);
        let mut area = AreaModel {
            tileset: None,
            width: 1,
            height: 1,
            height_step: 5.0,
            tiles: Vec::new(),
            objects: Vec::new(),
            hooks: Vec::new(),
            lighting: crate::Lighting::fields(&empty, &empty),
            grass: Vec::new(),
            border: Vec::new(),
            edge_table_missing: false,
            problems: Vec::new(),
        };
        let make_outline = |kind: ObjectKind, index: usize, z: f32| -> AreaObject {
            let mut o = AreaObject::placed(kind, index, &mg_gff::Struct::new(0));
            o.outline = vec![
                Vec3::new(-2.0, -2.0, z),
                Vec3::new(2.0, -2.0, z),
                Vec3::new(2.0, 2.0, z),
                Vec3::new(-2.0, 2.0, z),
            ];
            o
        };
        area.objects.push(make_outline(ObjectKind::Encounter, 0, 0.0));
        area.objects.push(make_outline(ObjectKind::Encounter, 1, 0.0));
        area.objects.push(make_outline(ObjectKind::Trigger, 0, 1.0));
        let ray = Ray { origin: Vec3::new(0.0, 0.0, 10.0), dir: Vec3::NEG_Z };
        let hits =
            pick_all_precisely(&area, &ray, &|_| (-Vec3::ONE, Vec3::ONE), &|_| None, &|_| true);
        // Trigger at z=1.0 is nearer (distance 9.0), followed by the two encounters at z=0.0 in index order.
        assert_eq!(hits, vec![2, 0, 1]);
    }
}
