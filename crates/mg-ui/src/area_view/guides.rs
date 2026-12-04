//! Alignment guides: while a placeable or door is moved (dragged, its
//! ghost from the palette or a paste), a line where one of its box's
//! edges or its middle lines up with a nearby placeable's or door's, and
//! a mark where it stands level with one (the owner's request of
//! 3 December 2026). A hint only: nothing is moved to a guide.
//!
//! Measured in the moved object's own frame (its facing), not the
//! world's: objects along a wall that is not on a world axis line up
//! there. A box lines up with another only where they face the same way
//! to within [`FACING_TOLERANCE`] (or a quarter turn from it): then their
//! edges are parallel.

use glam::{Mat4, Vec2, Vec3};
use mg_area::ObjectKind;

/// How far apart two objects' facings may be (modulo a quarter turn) for
/// their boxes to line up: 1°.
pub const FACING_TOLERANCE: f32 = std::f32::consts::PI / 180.0;
/// How close two bases must be for the objects to stand level, meters.
pub const LEVEL_TOLERANCE: f32 = 0.02;
/// How far from the moved object the others are looked at, meters.
pub const REACH: f32 = 20.0;
/// How close two edges must be on screen to line up, points: turned
/// into meters at the moved object's distance ([`tolerance`]).
pub const TOLERANCE_POINTS: f32 = 4.0;
/// The least and most that tolerance is in meters: close up, a few
/// points are under a centimeter; far out, they would call decimeters
/// lined up.
pub const TOLERANCE_METERS: (f32, f32) = (0.005, 0.1);
/// The most guides along each of the frame's two axes (and of level
/// marks): the nearest objects' first.
pub const PER_AXIS: usize = 2;

/// An object's box: its models' box in its own space, placed by its
/// transform (`AreaObject::model_transform`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GuideBox {
    pub transform: Mat4,
    pub bounds: (Vec3, Vec3),
}

/// Which of a box's edges (or its middle) along an axis.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Min,
    Middle,
    Max,
}

/// What a guide shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuideKind {
    /// Along `axis` of the moved object's frame (0 its own X, 1 its own
    /// Y), its `mover` edge or middle lines up with the other's `other`.
    /// The line runs along the other axis, through both boxes.
    Edge { axis: usize, mover: Side, other: Side },
    /// The two stand level: their boxes' bases at one height.
    Level,
}

/// One guide: what it shows, the object it lines up with (kind and
/// index in its list), the line to draw (world points) and the marks
/// on the other object.
#[derive(Debug, Clone, PartialEq)]
pub struct Guide {
    pub kind: GuideKind,
    pub with: (ObjectKind, usize),
    pub line: (Vec3, Vec3),
    pub marks: Vec<Vec3>,
}

/// The way a box faces on the ground (radians, its own X's bearing), or
/// `None` where it is tilted (its own Z not up) or placed at no number.
pub fn heading(transform: &Mat4) -> Option<f32> {
    let (x, z) = (transform.x_axis.truncate(), transform.z_axis.truncate());
    if !transform.is_finite() || x.truncate().length() < 1e-6 || z.length() < 1e-6 {
        return None;
    }
    // (Up to within the facing tolerance: a tilted box's edges are not
    // level lines to line up.)
    if z.normalize().z < FACING_TOLERANCE.cos() {
        return None;
    }
    Some(x.y.atan2(x.x))
}

/// How far `a` is from `b` modulo a quarter turn, radians (0 to 45°).
fn off_square(a: f32, b: f32) -> f32 {
    let quarter = std::f32::consts::FRAC_PI_2;
    let d = (a - b).rem_euclid(quarter);
    d.min(quarter - d)
}

/// A box measured in a frame: its extent along each of the frame's
/// axes and the heights of its base and top.
#[derive(Debug, Clone, Copy)]
struct Measured {
    lo: [f32; 2],
    hi: [f32; 2],
    base: f32,
    top: f32,
}

impl Measured {
    fn of(b: &GuideBox, axes: [Vec2; 2]) -> Measured {
        let (min, max) = b.bounds;
        let mut m = Measured {
            lo: [f32::INFINITY; 2],
            hi: [f32::NEG_INFINITY; 2],
            base: f32::INFINITY,
            top: f32::NEG_INFINITY,
        };
        for k in 0..8 {
            let corner = Vec3::new(
                if k & 1 == 0 { min.x } else { max.x },
                if k & 2 == 0 { min.y } else { max.y },
                if k & 4 == 0 { min.z } else { max.z },
            );
            let p = b.transform.transform_point3(corner);
            for (a, axis) in axes.iter().enumerate() {
                let along = p.truncate().dot(*axis);
                m.lo[a] = m.lo[a].min(along);
                m.hi[a] = m.hi[a].max(along);
            }
            m.base = m.base.min(p.z);
            m.top = m.top.max(p.z);
        }
        m
    }

    fn at(&self, axis: usize, side: Side) -> f32 {
        match side {
            Side::Min => self.lo[axis],
            Side::Middle => (self.lo[axis] + self.hi[axis]) * 0.5,
            Side::Max => self.hi[axis],
        }
    }

    fn middle(&self) -> Vec2 {
        Vec2::new(self.at(0, Side::Middle), self.at(1, Side::Middle))
    }
}

/// The edge tolerance in meters for `points_per_meter` (how many points
/// a meter across the view is at the moved object): [`TOLERANCE_POINTS`]
/// within [`TOLERANCE_METERS`].
pub fn tolerance(points_per_meter: f32) -> f32 {
    let (least, most) = TOLERANCE_METERS;
    if !(points_per_meter.is_finite() && points_per_meter > 0.0) {
        return least;
    }
    (TOLERANCE_POINTS / points_per_meter).clamp(least, most)
}

/// The guides between `mover` and the `others` (each with its kind and
/// index): edges and middles lined up within `tolerance` meters, and,
/// with `level`, bases at one height. At most [`PER_AXIS`] of each kind,
/// the nearest objects' first.
pub fn find(
    mover: &GuideBox,
    others: impl IntoIterator<Item = ((ObjectKind, usize), GuideBox)>,
    tolerance: f32,
    level: bool,
) -> Vec<Guide> {
    let Some(facing) = heading(&mover.transform) else { return Vec::new() };
    let axes = [Vec2::from_angle(facing), Vec2::from_angle(facing).perp()];
    let m = Measured::of(mover, axes);
    let world = |a: f32, b: f32, axis: usize, z: f32| {
        let (u, v) = if axis == 0 { (a, b) } else { (b, a) };
        (axes[0] * u + axes[1] * v).extend(z)
    };
    let from = mover.transform.w_axis.truncate().truncate();
    // (Its distance, how far off: the nearest first, then the closest.)
    let mut found: [Vec<(f32, f32, Guide)>; 3] = Default::default();
    for (with, other) in others {
        let at = other.transform.w_axis.truncate().truncate();
        let distance = at.distance(from);
        if distance > REACH {
            continue;
        }
        let o = Measured::of(&other, axes);
        if level && (o.base - m.base).abs() <= LEVEL_TOLERANCE {
            let (mine, theirs) = (m.middle(), o.middle());
            let a = world(mine.x, mine.y, 0, o.base);
            let b = world(theirs.x, theirs.y, 0, o.base);
            let line = (a, b);
            let guide = Guide { kind: GuideKind::Level, with, line, marks: vec![b] };
            found[2].push((distance, (o.base - m.base).abs(), guide));
        }
        let parallel = heading(&other.transform)
            .is_some_and(|theirs| off_square(theirs, facing) <= FACING_TOLERANCE);
        if !parallel {
            continue;
        }
        let z = m.top.max(o.top);
        for (axis, list) in found.iter_mut().take(2).enumerate() {
            let across = 1 - axis;
            let (start, end) = (m.lo[across].min(o.lo[across]), m.hi[across].max(o.hi[across]));
            let mut add = |mine: Side, theirs: Side| {
                let off = (m.at(axis, mine) - o.at(axis, theirs)).abs();
                if off > tolerance {
                    return false;
                }
                // (Along the other's edge: the line it lines up with.)
                let c = o.at(axis, theirs);
                let line = (world(c, start, axis, z), world(c, end, axis, z));
                let marks = vec![world(c, o.lo[across], axis, z), world(c, o.hi[across], axis, z)];
                let kind = GuideKind::Edge { axis, mover: mine, other: theirs };
                list.push((distance, off, Guide { kind, with, line, marks }));
                true
            };
            let mut edges = false;
            for mine in [Side::Min, Side::Max] {
                for theirs in [Side::Min, Side::Max] {
                    edges |= add(mine, theirs);
                }
            }
            // (Middles only where no edge lines up: two of a size would
            // show three lines for one, and a middle a hair closer than
            // an edge would take that edge's place.)
            if !edges {
                add(Side::Middle, Side::Middle);
            }
        }
    }
    let mut guides = Vec::new();
    for mut list in found {
        list.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
        guides.extend(list.into_iter().take(PER_AXIS).map(|(_, _, g)| g));
    }
    guides
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Quat;

    /// A box 2 m along its own X, 1 m along Y and 1.5 m high, its feet at
    /// `at`, facing `degrees`.
    fn boxed(at: Vec3, degrees: f32) -> GuideBox {
        let rotation = Quat::from_rotation_z(degrees.to_radians());
        GuideBox {
            transform: Mat4::from_rotation_translation(rotation, at),
            bounds: (Vec3::new(-1.0, -0.5, 0.0), Vec3::new(1.0, 0.5, 1.5)),
        }
    }

    fn other(at: Vec3, degrees: f32) -> ((ObjectKind, usize), GuideBox) {
        ((ObjectKind::Placeable, 0), boxed(at, degrees))
    }

    fn kinds(guides: &[Guide]) -> Vec<GuideKind> {
        guides.iter().map(|g| g.kind).collect()
    }

    const TOL: f32 = 0.02;

    /// Two of a size side by side, 4 m apart along their X: their far
    /// edges (Y min and Y max) line up, along axis 1; the line runs
    /// through both boxes, along the other's edge, with marks at the
    /// other's ends.
    #[test]
    fn side_by_side_edges_line_up_along_the_wall() {
        let mover = boxed(Vec3::new(4.0, 0.0, 0.0), 0.0);
        let guides = find(&mover, [other(Vec3::ZERO, 0.0)], TOL, false);
        assert_eq!(
            kinds(&guides),
            [
                GuideKind::Edge { axis: 1, mover: Side::Min, other: Side::Min },
                GuideKind::Edge { axis: 1, mover: Side::Max, other: Side::Max },
            ]
        );
        let g = &guides[1];
        assert!((g.line.0 - Vec3::new(-1.0, 0.5, 1.5)).length() < 1e-5, "{:?}", g.line);
        assert!((g.line.1 - Vec3::new(5.0, 0.5, 1.5)).length() < 1e-5, "{:?}", g.line);
        assert_eq!(g.marks.len(), 2);
        assert!((g.marks[0] - Vec3::new(-1.0, 0.5, 1.5)).length() < 1e-5);
        assert!((g.marks[1] - Vec3::new(1.0, 0.5, 1.5)).length() < 1e-5);
    }

    /// Off by more than the tolerance: no guide; within it: one (the
    /// line along the other's edge, not the moved one's).
    #[test]
    fn the_tolerance_decides() {
        let off = |by: f32| {
            let mover = boxed(Vec3::new(4.0, by, 0.0), 0.0);
            find(&mover, [other(Vec3::ZERO, 0.0)], TOL, false)
        };
        assert!(off(TOL * 1.5).is_empty(), "{:?}", off(TOL * 1.5));
        let near = off(TOL * 0.5);
        assert_eq!(near.len(), 2, "{near:?}");
        assert!((near[0].line.0.y + 0.5).abs() < 1e-5, "on the other's edge: {:?}", near[0].line);
    }

    /// A different size: one edge lines up (the tops, Y max), the
    /// others not; and middles where only they line up.
    #[test]
    fn an_edge_alone_and_middles_alone() {
        let mut small = boxed(Vec3::new(4.0, 0.0, 0.0), 0.0);
        small.bounds = (Vec3::new(-0.5, 0.0, 0.0), Vec3::new(0.5, 0.5, 1.0));
        let guides = find(&small, [other(Vec3::ZERO, 0.0)], TOL, false);
        assert_eq!(
            kinds(&guides),
            [GuideKind::Edge { axis: 1, mover: Side::Max, other: Side::Max }]
        );
        small.bounds = (Vec3::new(-0.5, -0.25, 0.0), Vec3::new(0.5, 0.25, 1.0));
        let guides = find(&small, [other(Vec3::ZERO, 0.0)], TOL, false);
        assert_eq!(
            kinds(&guides),
            [GuideKind::Edge { axis: 1, mover: Side::Middle, other: Side::Middle }]
        );
        // (Both edges within the tolerance, the middles closer than one
        // of them: the edges are shown, not the middles.)
        let mut near = other(Vec3::ZERO, 0.0);
        near.1.bounds.0.y = -0.49;
        let mover = boxed(Vec3::new(4.0, 0.0, 0.0), 0.0);
        let guides = find(&mover, [near], TOL, false);
        assert_eq!(
            kinds(&guides),
            [
                GuideKind::Edge { axis: 1, mover: Side::Max, other: Side::Max },
                GuideKind::Edge { axis: 1, mover: Side::Min, other: Side::Min },
            ]
        );
    }

    /// Both turned 7° (along a wall off the world's axes): they line up
    /// in their own frame, which the world's X and Y would miss; the line
    /// lies along the wall.
    #[test]
    fn a_turned_pair_lines_up_in_its_own_frame() {
        let along = Vec2::from_angle(7f32.to_radians()) * 4.0;
        let mover = boxed(along.extend(0.0), 7.0);
        let guides = find(&mover, [other(Vec3::ZERO, 7.0)], TOL, false);
        assert_eq!(guides.len(), 2, "{guides:?}");
        let line = guides[0].line;
        let bearing = (line.1 - line.0).truncate();
        assert!((bearing.y.atan2(bearing.x) - 7f32.to_radians()).abs() < 1e-4, "{line:?}");
        // (A quarter turn from it too: its edges are still parallel.)
        let guides = find(&mover, [other(Vec3::ZERO, 97.0)], TOL, false);
        assert!(!guides.is_empty(), "a quarter turn off still lines up");
    }

    /// Facing differently (by more than a degree): no guide.
    #[test]
    fn differing_facings_do_not_line_up() {
        let mover = boxed(Vec3::new(4.0, 0.0, 0.0), 0.0);
        assert!(find(&mover, [other(Vec3::ZERO, 3.0)], TOL, false).is_empty());
        assert!(!find(&mover, [other(Vec3::ZERO, 0.5)], TOL, false).is_empty());
    }

    /// Level: bases at one height within 2 cm, asked for alone; a
    /// tilted box lines up with nothing.
    #[test]
    fn level_bases_and_tilted_boxes() {
        let mover = boxed(Vec3::new(4.0, 3.0, 1.01), 30.0);
        let level = find(&mover, [other(Vec3::new(0.0, 0.0, 1.0), 0.0)], TOL, true);
        assert_eq!(kinds(&level), [GuideKind::Level]);
        assert!((level[0].line.1 - Vec3::new(0.0, 0.0, 1.0)).length() < 1e-5, "{level:?}");
        assert!(find(&mover, [other(Vec3::new(0.0, 0.0, 1.0), 0.0)], TOL, false).is_empty());
        let higher = find(&mover, [other(Vec3::new(0.0, 0.0, 1.05), 0.0)], TOL, true);
        assert!(higher.is_empty(), "{higher:?}");
        let mut tilted = boxed(Vec3::new(4.0, 0.0, 0.0), 0.0);
        tilted.transform *= Mat4::from_rotation_x(0.3);
        assert!(find(&tilted, [other(Vec3::ZERO, 0.0)], TOL, false).is_empty());
    }

    /// Two at most along an axis, the nearest first; none past reach.
    #[test]
    fn the_nearest_two_and_none_out_of_reach() {
        let mover = boxed(Vec3::ZERO, 0.0);
        let row = [3.0, 9.0, 6.0].map(|x| other(Vec3::new(x, 0.0, 0.0), 0.0));
        let row = row.into_iter().enumerate().map(|(k, ((kind, _), b))| ((kind, k), b));
        let mut small = mover;
        small.bounds = (Vec3::new(-0.5, -0.5, 0.0), Vec3::new(0.5, 0.0, 1.0));
        let guides = find(&small, row, TOL, false);
        let with: Vec<usize> = guides.iter().map(|g| g.with.1).collect();
        assert_eq!(with, [0, 2], "{guides:?}");
        let far = find(&mover, [other(Vec3::new(REACH + 1.0, 0.0, 0.0), 0.0)], TOL, false);
        assert!(far.is_empty());
    }

    /// The tolerance: four points in meters, within its bounds.
    #[test]
    fn the_tolerance_in_meters() {
        assert!((tolerance(100.0) - 0.04).abs() < 1e-6);
        assert_eq!(tolerance(10_000.0), TOLERANCE_METERS.0);
        assert_eq!(tolerance(1.0), TOLERANCE_METERS.1);
        assert_eq!(tolerance(0.0), TOLERANCE_METERS.0);
    }
}
