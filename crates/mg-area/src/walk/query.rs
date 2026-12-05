//! Where a creature may walk: the walkable surface of an area, its tiles'
//! walkmeshes ([`Ground`]) with its placeables' and doors' walkmeshes
//! standing on it, each door's of the state it is in. What a game client
//! moving its own character by the keys asks each frame ([`Walkable::slide`]),
//! as the server's own pathing walks creatures (settled by
//! `mg-corpus-tests/tests/engine_walk_query.rs`).
//!
//! - **Tiles**: a face is walkable when its surface material's
//!   surfacemat.2da `Walk` is 1 (read from the game's table, never assumed).
//!   A walk goes on from the face it is on, as the engine walks
//!   creatures, only into a face of its tile that has both ends of the
//!   edge it crosses ([`SNAP`]), at whatever slope (a welded ramp 1 m up
//!   over 10 cm is walked up and down); an edge no face of the tile goes
//!   on from that way is a wall (an edge of its own a step up or down,
//!   however small; a T-junction, even level). At a side of a tile's
//!   square it goes on into the tile beyond, its face there nearest in
//!   height (the engine walks across a seam 1 m high). Where faces lie
//!   over one another (a bridge over a river) the one nearest the height
//!   asked for is the ground there: the bridge's edge is a wall to a
//!   creature on the bridge, not to one in the river below.
//! - **Placeables and doors**: the faces of their walkmeshes (`.pwk`; `.dwk`,
//!   the state's surfaces) keep creatures out whatever their material (the
//!   engine goes round a placeable's of `Dirt` as round one of `Nonwalk`),
//!   seen from above (wherever the ground is under them), placed by
//!   the object's position and Bearing alone: visual transforms don't move
//!   walkmeshes in the engine (`walkmeshes_by_visual_transforms` in
//!   `engine_placeable_walkmesh.rs`). Their edges and corners are outside
//!   them: a walk along one goes on.
//!
//! The cost of a query: [`Walkable::point`] looks at the faces of one cell
//! of its tile's grid (about four) and the walkmeshes of the objects
//! listed in the 4 m cell it is in; [`Walkable::segment`] at the faces it
//! crosses and those around each crossing (a step of a frame crosses one or
//! two), and at the objects listed in the cells its box covers. Neither
//! reads game data or allocates more than a few cells' worth: a few
//! microseconds a frame (`a_query_costs_microseconds` measures it).

use std::collections::HashMap;
use std::sync::Arc;

use glam::{Mat4, Vec2, Vec3};
use mg_mdl::walkmesh::DoorState;
use mg_rules::GameData;

use super::{Ground, GroundTile, WalkFace};
use crate::{AreaModel, ObjectKind};

/// How far a point may be outside a tile's face and still be on it,
/// metres (faces meet with rounding errors of their own).
const EPS: f32 = 1e-4;

/// How far a walk stops short of the wall it meets, metres: the place it
/// stops at is on the walkable side (and walkable to [`Walkable::point`]),
/// so the next step from it starts on walkable ground and can't pass the
/// wall.
pub const STOP_SHORT: f32 = 1e-3;

/// How near a whole metre a vertex's coordinate is to be taken as that
/// metre when the engine joins a tile's faces, metres: 0.97 mm is, 0.99 mm
/// isn't (1/1024 m, a guess between them). Elsewhere two ends are one only
/// where they are equal: 0.01 mm apart aren't (`welds_by_the_engine`).
const SNAP: f32 = 1.0 / 1024.0;

/// How near two edges' crossings are for a walk to meet them at once (a
/// corner), metres.
const CORNER: f32 = 1e-3;

/// The side of the cells objects are listed in, metres.
const CELL: f32 = 4.0;

/// The ground at a point ([`Walkable::point`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spot {
    /// The ground's height there: the tile's face nearest the height asked.
    pub height: f32,
    /// That face's surface material (surfacemat.2da row).
    pub material: u32,
    /// Whether a creature may stand there: the material walks and no
    /// object's walkmesh is over it.
    pub walkable: bool,
    /// The object (its index in the area's objects) whose walkmesh keeps
    /// creatures off the point, if one does.
    pub object: Option<usize>,
}

/// What stopped a walk ([`Wall::by`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Blocker {
    /// A tile's face of a material that doesn't walk (surfacemat.2da row).
    Ground { material: u32 },
    /// The end of the walkmesh: the area's edge, a hole in its tiles, or
    /// an edge of a tile's face no face of it goes on from (a step up or
    /// down, a T-junction).
    Edge,
    /// An object's walkmesh: its index in the area's objects.
    Object { index: usize },
}

/// Where a walk met a wall ([`Walk::wall`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wall {
    /// Where the walk meets it, on the ground (the edge's point).
    pub at: Vec3,
    /// How far along the walk that is, 0 (its start) to 1.
    pub along: f32,
    /// The wall's normal, seen from above, pointing back to the walkable
    /// side it was met from: the walk's way less its part along this
    /// slides along the wall. At a corner (two edges met at once) the mean
    /// of the two.
    pub normal: Vec2,
    pub by: Blocker,
}

/// A walk's end ([`Walkable::segment`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Walk {
    /// Where it ended, on the ground: its end, or [`STOP_SHORT`] before the
    /// wall it met (never before its start).
    pub to: Vec3,
    /// The wall that stopped it, if one did.
    pub wall: Option<Wall>,
}

/// A placeable's or door's walkmesh, the faces of each state (a placeable
/// has one, as [`DoorState::Closed`]) in the object's space.
#[derive(Debug, Default)]
pub struct ObjectFaces {
    states: [Vec<WalkFace>; 3],
}

impl ObjectFaces {
    /// A walkmesh file's faces: a door's (`.dwk`) for each of its states, a
    /// placeable's (`.pwk`) for one.
    pub fn of(w: &mg_mdl::walkmesh::Walkmesh) -> ObjectFaces {
        let state = |s: Option<DoorState>| -> Vec<WalkFace> {
            (w.object_faces(s).into_iter())
                .map(|(c, material)| WalkFace { corners: c.map(Vec3::from), material })
                .collect()
        };
        match w.kind {
            mg_mdl::walkmesh::WalkmeshKind::Door => ObjectFaces {
                states: [
                    state(Some(DoorState::Closed)),
                    state(Some(DoorState::Open1)),
                    state(Some(DoorState::Open2)),
                ],
            },
            _ => ObjectFaces { states: [state(None), Vec::new(), Vec::new()] },
        }
    }

    /// The faces of `state` (a placeable's with `None`).
    pub fn faces(&self, state: Option<DoorState>) -> &[WalkFace] {
        &self.states[slot(state)]
    }
}

fn slot(state: Option<DoorState>) -> usize {
    match state {
        None | Some(DoorState::Closed) => 0,
        Some(DoorState::Open1) => 1,
        Some(DoorState::Open2) => 2,
    }
}

/// A door's state as the area's object has it (`AnimationState`: 1 opened
/// one way, 2 the other, else shut).
pub fn door_state(state: u8) -> DoorState {
    match state {
        1 => DoorState::Open1,
        2 => DoorState::Open2,
        _ => DoorState::Closed,
    }
}

/// An object's walkmesh placed: the triangles of its state that keep
/// creatures out, seen from above, in the area's space.
#[derive(Debug)]
struct Placed {
    faces: Arc<ObjectFaces>,
    to: Mat4,
    door: Option<DoorState>,
    triangles: Vec<[Vec2; 3]>,
    /// The cells it is listed in (`min` to `max`), none for no triangles.
    cells: Option<((i32, i32), (i32, i32))>,
}

/// An area's walkable surface: its placeables' and doors' walkmeshes
/// placed, each door's of its state, and which surface materials walk.
/// The tiles' are the area's [`Ground`], given to each query (a client
/// keeps one for its objects' heights already, and follows tiles a script
/// set with [`Ground::update_tiles`]).
///
/// It follows the area's objects as the area's scene does
/// ([`crate::AreaScene`]): [`update_objects`](Self::update_objects) for
/// objects moved, changed or added at the end, [`remove_objects`](Self::remove_objects)
/// for those taken out, and [`set_door`](Self::set_door) for a door
/// opened or shut, with no game data.
#[derive(Debug, Default)]
pub struct Walkable {
    /// surfacemat.2da's `Walk`, by row.
    walks: Vec<bool>,
    /// By object, in the area's order.
    objects: Vec<Option<Placed>>,
    /// The objects listed in each cell.
    cells: HashMap<(i32, i32), Vec<usize>>,
    /// Each walkmesh read, by model and whether it is a door's.
    cache: HashMap<(String, bool), Option<Arc<ObjectFaces>>>,
}

impl Walkable {
    /// `area`'s objects' walkmeshes placed, and surfacemat.2da's `Walk`
    /// column read (no row walks without the table).
    pub fn new(game: &GameData, area: &AreaModel) -> Walkable {
        let walks = match game.table("surfacemat") {
            Ok(t) => {
                (0..t.len()).map(|r| t.get(r, "Walk").is_some_and(|w| w.trim() == "1")).collect()
            }
            Err(_) => Vec::new(),
        };
        let mut w = Walkable::with_walks(walks);
        w.update(game, area);
        w
    }

    /// No objects, the materials `walks` says walk (by surfacemat.2da row):
    /// a query of tiles alone, or one whose objects are given
    /// ([`place`](Self::place)).
    pub fn with_walks(walks: Vec<bool>) -> Walkable {
        Walkable { walks, ..Walkable::default() }
    }

    /// Whether surface material `material` (surfacemat.2da row) walks.
    pub fn walks(&self, material: u32) -> bool {
        self.walks.get(material as usize).copied().unwrap_or(false)
    }

    /// Follows every object of `area` (after objects were taken out other
    /// than by [`remove_objects`](Self::remove_objects), or the area was
    /// read again). Doors take the state the object has.
    pub fn update(&mut self, game: &GameData, area: &AreaModel) {
        self.cells.clear();
        self.objects.clear();
        let all: Vec<usize> = (0..area.objects.len()).collect();
        self.update_objects(game, area, &all);
    }

    /// Follows objects `at` of `area` (their indexes) after they were
    /// moved, turned, built again or a door's state set
    /// ([`AreaObject::set_state`](crate::AreaObject::set_state)), and any
    /// added at its end, as [`AreaScene::update_objects`](crate::AreaScene::update_objects)
    /// is told: their walkmeshes placed again (one not read before is read).
    pub fn update_objects(&mut self, game: &GameData, area: &AreaModel, at: &[usize]) {
        let had = self.objects.len();
        self.objects.resize_with(area.objects.len().max(had), || None);
        let added = had..area.objects.len();
        for i in at.iter().copied().chain(added) {
            let Some(o) = area.objects.get(i) else { continue };
            let door = match o.kind {
                ObjectKind::Door => Some(door_state(o.state)),
                ObjectKind::Placeable => None,
                _ => {
                    self.place(i, None, Mat4::IDENTITY, None);
                    continue;
                }
            };
            let faces = o.preview.as_ref().and_then(|p| {
                let model = p.base.model.to_ascii_lowercase();
                (self.cache.entry((model.clone(), door.is_some())))
                    .or_insert_with(|| read_faces(game, &model, door.is_some()))
                    .clone()
            });
            self.place(i, faces, o.transform(), door);
        }
    }

    /// Lets go of the objects that were at `places` before they were taken
    /// out of the area (in any order; one given twice, or past the end,
    /// once or not at all), as [`AreaScene::remove_objects`](crate::AreaScene::remove_objects)
    /// is told: those after them move down.
    pub fn remove_objects(&mut self, places: &[usize]) {
        let mut places: Vec<usize> =
            places.iter().copied().filter(|&i| i < self.objects.len()).collect();
        places.sort_unstable();
        places.dedup();
        if places.is_empty() {
            return;
        }
        for i in 0..self.objects.len() {
            self.unlist(i);
        }
        for &i in places.iter().rev() {
            self.objects.remove(i);
        }
        for i in 0..self.objects.len() {
            self.list(i);
        }
    }

    /// Puts object `index`'s walkmesh `faces` (in its space) where `to`
    /// places it (its position and Bearing: [`AreaObject::transform`](crate::AreaObject::transform)),
    /// a door's of state `door`: what [`update_objects`](Self::update_objects)
    /// does with the walkmesh it reads. `None` takes it out (an object
    /// that keeps no one out).
    pub fn place(
        &mut self,
        index: usize,
        faces: Option<Arc<ObjectFaces>>,
        to: Mat4,
        door: Option<DoorState>,
    ) {
        if self.objects.len() <= index {
            self.objects.resize_with(index + 1, || None);
        }
        self.unlist(index);
        self.objects[index] =
            faces.map(|faces| Placed { faces, to, door, triangles: Vec::new(), cells: None });
        self.settle(index);
    }

    /// Sets door `index`'s state (as the server opened or shut it) without
    /// reading anything: its walkmesh is that state's from then on. False
    /// for an object that is no door with a walkmesh placed.
    pub fn set_door(&mut self, index: usize, state: DoorState) -> bool {
        let Some(Some(p)) = self.objects.get_mut(index) else { return false };
        if p.door.is_none() {
            return false;
        }
        if p.door != Some(state) {
            p.door = Some(state);
            self.unlist(index);
            self.settle(index);
        }
        true
    }

    /// Object `index`'s triangles placed and listed in their cells.
    fn settle(&mut self, index: usize) {
        if let Some(Some(p)) = self.objects.get_mut(index) {
            let to = p.to;
            p.triangles = (p.faces.faces(p.door).iter())
                .map(|f| f.corners.map(|c| to.transform_point3(c).truncate()))
                .filter(|t| (t[1] - t[0]).perp_dot(t[2] - t[0]).abs() > 1e-9)
                .collect();
            p.cells =
                box_of(p.triangles.iter().flatten().copied()).map(|(lo, hi)| (cell(lo), cell(hi)));
        }
        self.list(index);
    }

    fn list(&mut self, index: usize) {
        let Some(Some(Placed { cells: Some((lo, hi)), .. })) = self.objects.get(index) else {
            return;
        };
        let (lo, hi) = (*lo, *hi);
        for y in lo.1..=hi.1 {
            for x in lo.0..=hi.0 {
                self.cells.entry((x, y)).or_default().push(index);
            }
        }
    }

    fn unlist(&mut self, index: usize) {
        let Some(Some(Placed { cells: Some((lo, hi)), .. })) = self.objects.get(index) else {
            return;
        };
        let (lo, hi) = (*lo, *hi);
        for y in lo.1..=hi.1 {
            for x in lo.0..=hi.0 {
                if let Some(list) = self.cells.get_mut(&(x, y)) {
                    list.retain(|&i| i != index);
                    if list.is_empty() {
                        self.cells.remove(&(x, y));
                    }
                }
            }
        }
    }

    /// The object whose walkmesh is over `p`, if one is (inside one of its
    /// triangles by more than its edge).
    fn object_at(&self, p: Vec2) -> Option<usize> {
        let list = self.cells.get(&cell(p))?;
        list.iter().copied().find(|&i| self.objects[i].as_ref().is_some_and(|o| o.covers(p)))
    }

    /// The ground at `p`: the tile's face there nearest the height `near`
    /// (a walkable one of two as near), and whether a creature may stand
    /// there. `None` where there is no ground: outside the area, or where
    /// its tile has no walkmesh face. A point on the edge between two faces
    /// is on both (on the walkable one, if one is); a point on an
    /// object's walkmesh's edge is outside it.
    pub fn point(&self, ground: &Ground, p: Vec2, near: f32) -> Option<Spot> {
        let face = self.face_at(ground, p, near)?;
        let object = self.object_at(p);
        let height = face.height(p);
        let walkable = self.walks(face.material) && object.is_none();
        Some(Spot { height, material: face.material, walkable, object })
    }

    /// The face of `p`'s tile nearest `near` at `p`.
    fn face_at(&self, ground: &Ground, p: Vec2, near: f32) -> Option<Face> {
        // (A walk may end as far as EPS off its face, past the area's edge
        // or into a tile with no walkmesh.)
        let mut tiles: Vec<usize> = std::iter::once(Vec2::ZERO)
            .chain(
                [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)]
                    .map(|(x, y)| Vec2::new(x, y) * EPS),
            )
            .filter_map(|o| ground.tile_at(p + o))
            .collect();
        tiles.sort_unstable();
        tiles.dedup();
        let mut best: Option<(f32, bool, Face)> = None;
        for i in tiles {
            let Some(tile) = ground.tiles.get(i).and_then(Option::as_ref) else { continue };
            for f in faces_near(tile, i, p) {
                if !f.contains(p) {
                    continue;
                }
                let dz = (f.height(p) - near).abs();
                let walks = self.walks(f.material);
                let better = best.as_ref().is_none_or(|(bz, bw, _)| {
                    dz < bz - 1e-4 || ((dz - bz).abs() <= 1e-4 && walks && !bw)
                });
                if better {
                    best = Some((dz, walks, f));
                }
            }
        }
        best.map(|(_, _, f)| f)
    }

    /// A walk from `from` (on the ground, at its height) straight to `to`
    /// (seen from above): where it ends, and the first wall it met.
    ///
    /// A wall is an edge where walkable ground goes on as ground that isn't
    /// (a face whose material doesn't walk; past the area's edge or a hole
    /// in its tiles, an edge no face of its tile goes on from: an
    /// [`Edge`](Blocker::Edge)), or where an object's walkmesh begins.
    /// The walk ends [`STOP_SHORT`] before it, on the walkable side.
    ///
    /// A walk from where a creature may not stand isn't held there: it
    /// goes on over ground that doesn't walk until it comes onto ground
    /// that does (a wall stops it only after that), and out of an object's
    /// walkmesh it starts deeper than [`STOP_SHORT`] in (that object stops it
    /// no more on this walk), so a character the server put there can step
    /// out. One that starts less deep in one is on its wall: going further
    /// in it stops at once, [`STOP_SHORT`] off it. A walk from where
    /// there is no ground at all (outside the area) has nothing to walk on
    /// or meet: it ends at `to`, at `from`'s height; and so does one from
    /// ground that doesn't walk that leaves the walkmesh before it comes
    /// onto ground that does. Objects stop a walk on any ground.
    pub fn segment(&self, ground: &Ground, from: Vec3, to: Vec2) -> Walk {
        let a = from.truncate();
        let d = to - a;
        let free = Walk { to: to.extend(from.z), wall: None };
        let Some(start) = self.face_at(ground, a, from.z) else { return free };
        // (The objects first: the walk over the ground goes no further
        // than the first one met.)
        let object = self.first_object(a, to);
        let end = object.map_or(1.0, |(t, _, _)| t);
        let mut face = start;
        let mut on_walkable = self.walks(face.material);
        let mut t = 0.0f32;
        loop {
            let (exit, line, edges) = face.exit(a, d, t);
            if line >= end {
                break;
            }
            let on = a + d * line;
            let next = self.next_face(ground, &face, a, d, exit, on, !on_walkable);
            let walks_next = next.as_ref().is_some_and(|f| self.walks(f.material));
            if on_walkable && !walks_next {
                let normal = (self.ground_normal(ground, &face, on, d))
                    .unwrap_or_else(|| face.inward(&edges));
                let by = next.map_or(Blocker::Edge, |f| Blocker::Ground { material: f.material });
                return self.stopped(ground, a, d, line, &face, normal, by);
            }
            let Some(next) = next else {
                // (From unwalkable ground off the walkmesh: nothing more.)
                return free;
            };
            face = next;
            on_walkable |= walks_next;
            t = exit;
        }
        // (Where two faces that don't go on into each other lie at the
        // walk's end, within EPS, the next walk may start on the other: it
        // ends before them instead.)
        let last = a + d * end;
        if object.is_none() && on_walkable && !self.keeps(ground, &face, last) {
            let normal = self.ground_normal(ground, &face, last, d);
            return self.stopped(
                ground,
                a,
                d,
                1.0,
                &face,
                normal.unwrap_or_default(),
                Blocker::Edge,
            );
        }
        // (An object stops it on any ground, walkable or not.)
        match object {
            Some((t, normal, index)) => {
                self.stopped(ground, a, d, t, &face, normal, Blocker::Object { index })
            }
            None => Walk { to: to.extend(face.height(to)), wall: None },
        }
    }

    /// Whether a walk that starts at `p`, where one on `face` ended, starts
    /// on `face` or a walkable face that goes on from it there.
    fn keeps(&self, ground: &Ground, face: &Face, p: Vec2) -> bool {
        let Some(g) = self.face_at(ground, p, face.height(p)) else { return false };
        let is = |f: &Face| (f.tile, f.index) == (g.tile, g.index);
        is(face) || (self.walks(g.material) && self.around(ground, face, p, true).iter().any(is))
    }

    /// A walk stopped at the wall `t` of the way `a` + `d`, on `face`:
    /// [`STOP_SHORT`] off it along its normal (back along the walk, for
    /// none), which a walk along the wall at a grazing angle can't round
    /// to the wall's far side; where that isn't on the same ground (in a
    /// narrow corner), back along the walk, or where it began.
    #[allow(clippy::too_many_arguments)]
    fn stopped(
        &self,
        ground: &Ground,
        a: Vec2,
        d: Vec2,
        t: f32,
        face: &Face,
        normal: Vec2,
        by: Blocker,
    ) -> Walk {
        let at = a + d * t;
        let back = a + d * (t - STOP_SHORT / d.length().max(1e-9)).max(0.0);
        let off = if normal != Vec2::ZERO { at + normal * STOP_SHORT } else { back };
        let on_walkable = self.walks(face.material);
        let stop = [off, back]
            .into_iter()
            .find(|&p| !on_walkable || self.keeps(ground, face, p))
            .unwrap_or(a);
        let wall = Wall { at: at.extend(face.height(at)), along: t, normal, by };
        let height = match stop == a {
            true => self.face_at(ground, a, face.height(a)).map_or(face.height(a), |f| f.height(a)),
            false => face.height(stop),
        };
        Walk { to: stop.extend(height), wall: Some(wall) }
    }

    /// The first object's walkmesh the walk `a` to `b` goes into: how far
    /// along, the edge's normal (out of it) and the object. Those `a` is in
    /// are left out.
    fn first_object(&self, a: Vec2, b: Vec2) -> Option<(f32, Vec2, usize)> {
        let (lo, hi) = (cell(a.min(b)), cell(a.max(b)));
        let d = b - a;
        let mut best: Option<(f32, Vec2, usize)> = None;
        let mut seen = Vec::new();
        // (The cells of the walk's box that list objects, in the order a
        // pass over the box meets them: those listed where the box has
        // more cells than are listed, as a walk towards a far or infinite
        // point has.)
        let span = |l: i32, h: i32| i64::from(h) - i64::from(l) + 1;
        let listed: Vec<(i32, i32)> =
            if span(lo.0, hi.0).saturating_mul(span(lo.1, hi.1)) > self.cells.len() as i64 {
                let mut listed: Vec<(i32, i32)> = (self.cells.keys().copied())
                    .filter(|&(x, y)| (lo.0..=hi.0).contains(&x) && (lo.1..=hi.1).contains(&y))
                    .collect();
                listed.sort_unstable_by_key(|&(x, y)| (y, x));
                listed
            } else {
                (lo.1..=hi.1).flat_map(|y| (lo.0..=hi.0).map(move |x| (x, y))).collect()
            };
        for (x, y) in listed {
            for &i in self.cells.get(&(x, y)).map_or(&[][..], Vec::as_slice) {
                if seen.contains(&i) {
                    continue;
                }
                seen.push(i);
                let Some(o) = &self.objects[i] else { continue };
                // (Deep in it: walked out of freely. Within STOP_SHORT of
                // its edge: on its wall, stopped at once going further in.)
                let t = if o.covers(a) {
                    if o.deep(a) || self.object_normal(i, a, d).is_none() {
                        continue;
                    }
                    Some(0.0)
                } else {
                    o.entry(a, d)
                };
                if let Some(t) = t
                    && best.is_none_or(|(bt, _, _)| t < bt)
                {
                    best = Some((t, Vec2::ZERO, i));
                }
            }
        }
        best.map(|(t, _, i)| {
            let normal = self.object_normal(i, a + d * t, d);
            (t, normal.unwrap_or_else(|| -d.normalize_or_zero()), i)
        })
    }

    /// The face across `f`'s edge `k` near `p` (a point on it): of its
    /// tile, one whose edge has both of that edge's ends ([`Face::joined`]),
    /// the one beyond it if two do; where the edge is on a side of the
    /// tile's square and none does, the face of the tile beyond that is
    /// nearest in height there (tiles go on into each other at their sides
    /// at any height). `None`: none goes on from it there (the end of the
    /// walkmesh, a step however small, a T-junction).
    fn across(&self, ground: &Ground, f: &Face, k: usize, p: Vec2) -> Option<Face> {
        let (n, _) = f.edge(k, p);
        let (inside, out) = (p + n * 1e-3, p - n * 1e-3);
        let tile = ground.tiles.get(f.tile).and_then(Option::as_ref)?;
        let joined: Vec<Face> = faces_near(tile, f.tile, p).filter(|g| f.joined(k, g)).collect();
        if let Some(g) = joined.iter().find(|g| g.contains(out)).or(joined.first()) {
            return Some(*g);
        }
        let beyond = ground.tile_at(out);
        if beyond == ground.tile_at(inside) {
            return None;
        }
        let height = f.height(p);
        let mut best: Option<(f32, bool, Face)> = None;
        for i in beyond.into_iter().chain(ground.overhangs.iter().copied()) {
            if i == f.tile {
                continue;
            }
            let Some(tile) = ground.tiles.get(i).and_then(Option::as_ref) else { continue };
            for g in faces_near(tile, i, out).filter(|g| g.contains(out)) {
                let dz = (g.height(out) - height).abs();
                let walks = self.walks(g.material);
                let better = best.as_ref().is_none_or(|(bz, bw, _)| {
                    dz < bz - 1e-4 || ((dz - bz).abs() <= 1e-4 && walks && !bw)
                });
                if better {
                    best = Some((dz, walks, g));
                }
            }
        }
        best.map(|(_, _, g)| g)
    }

    /// The faces that go on from `face` round `v` (across its edges that
    /// pass `v`, and theirs: [`across`](Self::across)), `face` first;
    /// through faces that walk alone if `walking`. At most 32.
    fn around(&self, ground: &Ground, face: &Face, v: Vec2, walking: bool) -> Vec<Face> {
        let mut found = vec![*face];
        let mut next = 0;
        while next < found.len() && found.len() < 32 {
            let f = found[next];
            next += 1;
            if walking && !self.walks(f.material) {
                continue;
            }
            for k in edges_near(&f.flat(), v) {
                let Some(g) = self.across(ground, &f, k, v) else { continue };
                if !found.iter().any(|h| (h.tile, h.index) == (g.tile, g.index)) {
                    found.push(g);
                }
            }
        }
        found
    }

    /// The normal of the walls at `v` (an edge's, or a corner's two) that
    /// the walk's way `d` goes into from `face`: of the walkable faces that
    /// go on from it round `v`, the edges through `v` that no walkable face
    /// goes on from, pointing back onto them; their mean.
    fn ground_normal(&self, ground: &Ground, face: &Face, v: Vec2, d: Vec2) -> Option<Vec2> {
        let mut normals: Vec<Vec2> = Vec::new();
        for f in self.around(ground, face, v, true) {
            if !self.walks(f.material) {
                continue;
            }
            for k in edges_near(&f.flat(), v) {
                if self.across(ground, &f, k, v).is_some_and(|g| self.walks(g.material)) {
                    continue;
                }
                let (n, _) = f.edge(k, v);
                if n.dot(d) < 0.0 && !normals.iter().any(|m| m.dot(n) > 0.9999) {
                    normals.push(n);
                }
            }
        }
        let sum: Vec2 = normals.iter().sum();
        (sum.length() > 1e-6).then(|| sum.normalize())
    }

    /// The normal of object `i`'s walkmesh's edges at `v` (one, or a
    /// corner's two: edges no other of its triangles is across) that the
    /// walk's way `d` goes into, pointing out of it; their mean.
    fn object_normal(&self, i: usize, v: Vec2, d: Vec2) -> Option<Vec2> {
        let o = self.objects.get(i)?.as_ref()?;
        let mut normals: Vec<Vec2> = Vec::new();
        for (j, tri) in o.triangles.iter().enumerate() {
            for (n, probe) in edges_through(tri, v) {
                let inside = |t: &[Vec2; 3]| (0..3).all(|k| edge_of(t, k, probe).1 >= -EPS);
                if o.triangles.iter().enumerate().any(|(k, t)| k != j && inside(t)) {
                    continue;
                }
                let n = -n;
                if n.dot(d) < 0.0 && !normals.iter().any(|m| m.dot(n) > 0.9999) {
                    normals.push(n);
                }
            }
        }
        let sum: Vec2 = normals.iter().sum();
        (sum.length() > 1e-6).then(|| sum.normalize())
    }

    /// The face the walk goes on onto from `face` at `t`, where it crosses
    /// its edge at `v`: of the faces that go on from it round `v`
    /// through walkable faces ([`around`](Self::around): a walk through a
    /// vertex where two walkable faces touch between two that don't
    /// doesn't pass), one with the walk's point on it that the walk goes
    /// into, the nearest in height (a walkable one of two as near). From
    /// ground that doesn't walk (`stepping_out`), through any faces, and
    /// failing those any face of the tiles there.
    #[allow(clippy::too_many_arguments)]
    fn next_face(
        &self,
        ground: &Ground,
        face: &Face,
        a: Vec2,
        d: Vec2,
        t: f32,
        v: Vec2,
        stepping_out: bool,
    ) -> Option<Face> {
        let at = a + d * t;
        let height = face.height(at);
        let goes_into = |f: &Face| f.contains(at) && f.exit(a, d, t).0 > t + 1e-6;
        let mut found: Vec<Face> = self
            .around(ground, face, v, !stepping_out)
            .into_iter()
            .skip(1)
            .filter(goes_into)
            .collect();
        if found.is_empty() && stepping_out {
            let ahead = at + d.normalize_or_zero() * 1e-3;
            let mut tiles = [ground.tile_at(at), ground.tile_at(ahead)];
            if tiles[0] == tiles[1] {
                tiles[1] = None;
            }
            for i in tiles.into_iter().flatten().chain(ground.overhangs.iter().copied()) {
                let Some(tile) = ground.tiles.get(i).and_then(Option::as_ref) else { continue };
                found.extend(
                    faces_near(tile, i, at)
                        .filter(|f| (f.tile, f.index) != (face.tile, face.index) && goes_into(f)),
                );
            }
        }
        let mut best: Option<(f32, bool, Face)> = None;
        for f in found {
            let dz = (f.height(at) - height).abs();
            let walks = self.walks(f.material);
            let better = best.as_ref().is_none_or(|(bz, bw, _)| {
                dz < bz - 1e-4 || ((dz - bz).abs() <= 1e-4 && walks && !bw)
            });
            if better {
                best = Some((dz, walks, f));
            }
        }
        best.map(|(_, _, f)| f)
    }

    /// A walk from `from` towards `to` that slides along the walls it
    /// meets (at most `turns` times: two keep it in a corner), as a
    /// character driven by the keys moves: where it ends, on the ground.
    pub fn slide(&self, ground: &Ground, from: Vec3, to: Vec2, turns: usize) -> Vec3 {
        let mut at = from;
        let mut want = to;
        for _ in 0..=turns {
            let walk = self.segment(ground, at, want);
            let Some(wall) = walk.wall else { return walk.to };
            let left = want - walk.to.truncate();
            let along = left - wall.normal * left.dot(wall.normal).min(0.0);
            at = walk.to;
            if along.length_squared() < 1e-12 {
                return at;
            }
            want = at.truncate() + along;
        }
        at
    }
}

/// The walkmesh of `model` (a door's with `door`), read from the game.
fn read_faces(game: &GameData, model: &str, door: bool) -> Option<Arc<ObjectFaces>> {
    use mg_mdl::walkmesh::WalkmeshKind;
    let (restype, kind) = if door {
        (mg_core::ResType::DWK, WalkmeshKind::Door)
    } else {
        (mg_core::ResType::PWK, WalkmeshKind::Placeable)
    };
    let data = game.resman.get_named(model, restype).ok()?;
    let w = mg_mdl::walkmesh::Walkmesh::read(&data, kind).ok()?;
    Some(Arc::new(ObjectFaces::of(&w)))
}

fn cell(p: Vec2) -> (i32, i32) {
    let c = (p / CELL).floor();
    (c.x.clamp(-1e6, 1e6) as i32, c.y.clamp(-1e6, 1e6) as i32)
}

fn box_of(points: impl Iterator<Item = Vec2>) -> Option<(Vec2, Vec2)> {
    points
        .fold(None, |b, p| Some(b.map_or((p, p), |(lo, hi): (Vec2, Vec2)| (lo.min(p), hi.max(p)))))
}

/// A tile's face in the area's space.
#[derive(Debug, Clone, Copy)]
struct Face {
    tile: usize,
    index: usize,
    corners: [Vec3; 3],
    material: u32,
    /// Its corners in its tile's own space, as the engine joins faces by
    /// them ([`snapped`]).
    ends: [Vec3; 3],
}

/// The faces of tile `i` listed where `p` is (its grid's cell), placed.
fn faces_near(tile: &GroundTile, i: usize, p: Vec2) -> impl Iterator<Item = Face> + '_ {
    let local = tile.inv.transform_point3(p.extend(0.0)).truncate();
    let e = 1e-3;
    let outside = local.x < tile.walk.min.x - e
        || local.y < tile.walk.min.y - e
        || local.x > tile.walk.max.x + e
        || local.y > tile.walk.max.y + e;
    let at = if outside { &[][..] } else { tile.grid.at(local) };
    at.iter().filter_map(move |&k| {
        let f = tile.walk.faces.get(k as usize)?;
        let ends = f.corners.map(snapped);
        let corners = ends.map(|c| tile.to.transform_point3(c));
        let [a, b, c] = corners.map(Vec3::truncate);
        ((b - a).perp_dot(c - a).abs() > 1e-9).then_some(Face {
            tile: i,
            index: k as usize,
            corners,
            material: f.material,
            ends,
        })
    })
}

impl Face {
    fn flat(&self) -> [Vec2; 3] {
        self.corners.map(Vec3::truncate)
    }

    /// Edge `k`'s inward normal (unit) and the signed distance of `p` from
    /// it (positive inside).
    fn edge(&self, k: usize, p: Vec2) -> (Vec2, f32) {
        edge_of(&self.flat(), k, p)
    }

    fn contains(&self, p: Vec2) -> bool {
        self.within(p, EPS)
    }

    /// Whether `p` is on it or outside it by no more than `by`.
    fn within(&self, p: Vec2, by: f32) -> bool {
        (0..3).all(|k| self.edge(k, p).1 >= -by)
    }

    /// The height of its plane over `p`.
    fn height(&self, p: Vec2) -> f32 {
        let [a, b, c] = self.corners;
        let (a2, b2, c2) = (a.truncate(), b.truncate(), c.truncate());
        let den = (b2 - a2).perp_dot(c2 - a2);
        let u = (p - a2).perp_dot(c2 - a2) / den;
        let v = (b2 - a2).perp_dot(p - a2) / den;
        a.z + u * (b.z - a.z) + v * (c.z - a.z)
    }

    /// Where the walk `a` + `d`·t (from `t`) leaves it (further than
    /// [`EPS`] outside), where it crosses the edge, and the edges it leaves by (two at a corner: met
    /// within [`CORNER`] of each other): 1 or more if it doesn't before its
    /// end. A walk along an edge doesn't leave by it.
    fn exit(&self, a: Vec2, d: Vec2, from: f32) -> (f32, f32, Vec<usize>) {
        let len = d.length().max(1e-9);
        let mut crossings: Vec<(f32, f32, usize)> = Vec::new();
        for k in 0..3 {
            let (n, dist) = self.edge(k, a);
            let rate = n.dot(d);
            if rate >= -1e-12 {
                continue;
            }
            // (Where it leaves, EPS out; and where it crosses the edge.)
            crossings.push((((-dist - EPS) / rate).max(from), -dist / rate, k));
        }
        let Some(&(best, line, _)) = crossings.iter().min_by(|x, y| x.0.total_cmp(&y.0)) else {
            return (f32::INFINITY, f32::INFINITY, Vec::new());
        };
        let edges = (crossings.iter())
            .filter(|(_, l, _)| (l - line).abs() * len <= CORNER)
            .map(|c| c.2)
            .collect();
        (best, line.max(from), edges)
    }

    /// Whether `other`, a face of its tile, has an edge with both ends of
    /// its edge `k` (as [`snapped`]): a walk
    /// goes on into it across that edge.
    fn joined(&self, k: usize, other: &Face) -> bool {
        if (other.tile, other.index) == (self.tile, self.index) || other.tile != self.tile {
            return false;
        }
        let same = |i: usize, j: usize| self.ends[i] == other.ends[j];
        let (p, q) = (k, (k + 1) % 3);
        (0..3).any(|m| {
            let (r, s) = (m, (m + 1) % 3);
            (same(p, s) && same(q, r)) || (same(p, r) && same(q, s))
        })
    }

    /// The inward normal of `edges` (their mean).
    fn inward(&self, edges: &[usize]) -> Vec2 {
        let sum: Vec2 = edges.iter().map(|&k| self.edge(k, Vec2::ZERO).0).sum();
        sum.normalize_or_zero()
    }
}

/// `v` (a tile's own space) with each coordinate nearer a whole metre than
/// [`SNAP`] put on it.
fn snapped(v: Vec3) -> Vec3 {
    let on = v.round();
    Vec3::select((v - on).abs().cmplt(Vec3::splat(SNAP)), on, v)
}

/// Edge `k` of triangle `t`: its inward normal (unit) and the signed
/// distance of `p` from it (positive inside), whichever way it is wound.
fn edge_of(t: &[Vec2; 3], k: usize, p: Vec2) -> (Vec2, f32) {
    let (a, b) = (t[k], t[(k + 1) % 3]);
    let wind = (t[1] - t[0]).perp_dot(t[2] - t[0]).signum();
    let n = (b - a).perp().normalize_or_zero() * wind;
    (n, n.dot(p - a))
}

/// The edges of triangle `t` that pass within [`CORNER`] of `v`.
fn edges_near(t: &[Vec2; 3], v: Vec2) -> impl Iterator<Item = usize> + '_ {
    (0..3).filter(move |&k| {
        let (p, q) = (t[k], t[(k + 1) % 3]);
        let e = q - p;
        let s = ((v - p).dot(e) / e.length_squared().max(1e-12)).clamp(0.0, 1.0);
        (p + e * s).distance(v) <= CORNER
    })
}

/// The edges of triangle `t` that pass within [`CORNER`] of `v`: each one's
/// inward normal, and a point just across it near `v` (outside `t`).
fn edges_through(t: &[Vec2; 3], v: Vec2) -> impl Iterator<Item = (Vec2, Vec2)> + '_ {
    (0..3).filter_map(move |k| {
        let (p, q) = (t[k], t[(k + 1) % 3]);
        let e = q - p;
        let s = ((v - p).dot(e) / e.length_squared().max(1e-12)).clamp(0.0, 1.0);
        if (p + e * s).distance(v) > CORNER {
            return None;
        }
        let (n, _) = edge_of(t, k, v);
        // (Along the edge from `v` towards its further end, a little
        // across it.)
        let far = if p.distance(v) > q.distance(v) { p } else { q };
        let along = far - v;
        let step = (along.length() * 0.5).min(0.01);
        Some((n, v + along.normalize_or_zero() * step - n * 2e-3))
    })
}

/// Whether `p` is inside triangle `t` by more than [`EPS`].
fn strictly_in(t: &[Vec2; 3], p: Vec2) -> bool {
    (0..3).all(|k| edge_of(t, k, p).1 > EPS)
}

impl Placed {
    /// Whether `p` is inside its walkmesh (seen from above): further than
    /// [`EPS`] inside a triangle of it, or on an edge between two (all round
    /// `p` on one or another). Its outer edges and corners are outside.
    fn covers(&self, p: Vec2) -> bool {
        if self.triangles.iter().any(|t| strictly_in(t, p)) {
            return true;
        }
        if !self.triangles.iter().any(|t| loosely_in(t, p)) {
            return false;
        }
        (0..8).all(|k| {
            let (s, c) = (k as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
            let q = p + Vec2::new(c, s) * (4.0 * EPS);
            self.triangles.iter().any(|t| loosely_in(t, q))
        })
    }

    /// Whether `p` is inside it by more than [`STOP_SHORT`] all round.
    fn deep(&self, p: Vec2) -> bool {
        self.covers(p)
            && (0..8).all(|k| {
                let (s, c) = (k as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
                let q = p + Vec2::new(c, s) * STOP_SHORT;
                self.triangles.iter().any(|t| loosely_in(t, q))
            })
    }

    /// Where the walk `a` + `d`·t (t from 0 to 1) first goes into it: the
    /// start of the first of its triangles' stretches of the walk that
    /// runs inside it (not along its outer edge).
    fn entry(&self, a: Vec2, d: Vec2) -> Option<f32> {
        let mut best: Option<f32> = None;
        for tri in &self.triangles {
            let Some((t0, t1)) = clip(tri, a, d) else { continue };
            let t1 = t1.min(1.0);
            if t1 <= t0 || best.is_some_and(|b| b <= t0) {
                continue;
            }
            // (Its middle, or its end where the walk ends on it.)
            if self.covers(a + d * ((t0 + t1) / 2.0)) || self.covers(a + d * t1) {
                best = Some(t0);
            }
        }
        best
    }
}

/// Whether `p` is on triangle `t` or outside it by no more than [`EPS`].
fn loosely_in(t: &[Vec2; 3], p: Vec2) -> bool {
    (0..3).all(|k| edge_of(t, k, p).1 >= -EPS)
}

/// The stretch of the walk `a` + `d`·t (t from 0) on triangle `tri`, its
/// edges in.
fn clip(tri: &[Vec2; 3], a: Vec2, d: Vec2) -> Option<(f32, f32)> {
    let (mut t0, mut t1) = (0.0f32, f32::INFINITY);
    for k in 0..3 {
        let (n, dist) = edge_of(tri, k, a);
        let rate = n.dot(d);
        if rate.abs() < 1e-12 {
            if dist < -EPS {
                return None;
            }
            continue;
        }
        let t = -dist / rate;
        if rate > 0.0 {
            t0 = t0.max(t);
        } else {
            t1 = t1.min(t);
        }
    }
    (t0 <= t1).then_some((t0, t1))
}

#[cfg(test)]
mod tests;
