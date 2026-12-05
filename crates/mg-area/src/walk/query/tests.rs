//! The walkable surface's queries on walkmeshes of our own (no game data):
//! three tiles in a row (x 0 to 30, y 0 to 10) of 2 m squares of grass,
//! each square two faces split along its diagonal:
//!
//! - tile 0: a block of `Nonwalk` (rows 2 and 3, columns 2 and 3: x and y
//!   4 to 8);
//! - tile 1: turned a quarter, with a placeable (a 2 m square, x 14 to 16,
//!   y 4 to 6), another of a material that walks (x 14 to 16, y 7.5 to
//!   9.5) and a door (shut, a box x 11 to 13, y 1.85 to 2.15; open,
//!   its leaf x 10.85 to 11.15, y 2 to 4) on it;
//! - tile 2: a bridge's deck 2 m up across it (y 4 to 6) over the grass.

use std::sync::Arc;

use glam::{Mat4, Quat, Vec2, Vec3};
use mg_mdl::walkmesh::{DoorState, WalkmeshKind};

use super::*;
use crate::walk::{FaceGrid, Ground, GroundTile, WalkFace, Walkmesh};

const GRASS: u32 = 3;
const NONWALK: u32 = 7;
const PLACEABLE: usize = 0;
const DOOR: usize = 1;
const WALKABLE_PWK: usize = 2;

/// surfacemat.2da's `Walk`, as the game's first rows have it.
fn walks() -> Vec<bool> {
    vec![false, true, false, true, true, true, true, false]
}

/// A 10 m tile (-5 to 5) of 2 m squares, the material of each by
/// `material(column, row)`, at height `z`; and, with `deck`, a deck at
/// height 2 over rows 2 (y -1 to 1).
fn tile(material: impl Fn(usize, usize) -> u32, deck: bool) -> Walkmesh {
    let mut faces = Vec::new();
    let mut square = |x: usize, y: usize, z: f32, m: u32| {
        let (x0, y0) = (x as f32 * 2.0 - 5.0, y as f32 * 2.0 - 5.0);
        let c = |dx: f32, dy: f32| Vec3::new(x0 + dx, y0 + dy, z);
        faces.push(WalkFace { corners: [c(0., 0.), c(2., 0.), c(2., 2.)], material: m });
        faces.push(WalkFace { corners: [c(0., 0.), c(2., 2.), c(0., 2.)], material: m });
    };
    for y in 0..5 {
        for x in 0..5 {
            square(x, y, 0.0, material(x, y));
        }
    }
    if deck {
        let c = |x: f32, y: f32| Vec3::new(x, y, 2.0);
        faces.push(WalkFace { corners: [c(-5., -1.), c(5., -1.), c(5., 1.)], material: 5 });
        faces.push(WalkFace { corners: [c(-5., -1.), c(5., 1.), c(-5., 1.)], material: 5 });
    }
    let (min, max) = mg_render::box_of(faces.iter().flat_map(|f| f.corners)).unwrap();
    Walkmesh { faces, min, max }
}

fn ground() -> Ground {
    ground_with(None)
}

/// [`ground`] with `extra` among tile 0's faces, last.
fn ground_with(extra: Option<WalkFace>) -> Ground {
    let block = |x: usize, y: usize| {
        if (2..4).contains(&x) && (2..4).contains(&y) { NONWALK } else { GRASS }
    };
    let mut first = tile(block, false);
    first.faces.extend(extra);
    let tiles = [
        (first, Mat4::from_translation(Vec3::new(5.0, 5.0, 0.0))),
        (
            tile(|_, _| GRASS, false),
            Mat4::from_rotation_translation(
                Quat::from_rotation_z(std::f32::consts::FRAC_PI_2),
                Vec3::new(15.0, 5.0, 0.0),
            ),
        ),
        (tile(|_, _| GRASS, true), Mat4::from_translation(Vec3::new(25.0, 5.0, 0.0))),
    ];
    let tiles = tiles
        .into_iter()
        .map(|(w, to)| {
            let grid = Arc::new(FaceGrid::of(&w));
            Some(Ground::place_tile((Arc::new(w), grid), to))
        })
        .collect::<Vec<Option<GroundTile>>>();
    let mut g = Ground { tiles, width: 3, ..Ground::default() };
    g.settle_bounds();
    g
}

/// A placeable's walkmesh: a square `2 * half` across of `material`.
fn pwk(half: f32, material: u32) -> Arc<ObjectFaces> {
    let h = half;
    let text = format!(
        "node trimesh sq_wg\n  parent sq_pwk\n  verts 4\n    -{h} -{h} 0\n    {h} -{h} 0\n    \
         -{h} {h} 0\n    {h} {h} 0\n  faces 2\n    2 0 3  1  0 0 0  {material}\n    \
         1 3 0  1  0 0 0  {material}\nendnode\n"
    );
    let w = mg_mdl::walkmesh::Walkmesh::read(text.as_bytes(), WalkmeshKind::Placeable).unwrap();
    Arc::new(ObjectFaces::of(&w))
}

/// A door's walkmesh, as the game's are made: shut, a box 2 m along X and
/// 0.3 m across at its origin; opened one way, its leaf swung a quarter
/// about its hinge (x -1), 0.3 m across, 2 m to the north.
fn dwk() -> Arc<ObjectFaces> {
    let box_of = |name: &str, x0: f32, y0: f32, x1: f32, y1: f32| {
        format!(
            "node trimesh dr_wg_{name}\n  parent dr_dwk\n  verts 4\n    {x0} {y0} 0\n    \
             {x1} {y0} 0\n    {x0} {y1} 0\n    {x1} {y1} 0\n  faces 2\n    \
             0 1 3  1  0 0 0  7\n    0 3 2  1  0 0 0  7\nendnode\n"
        )
    };
    let text = box_of("closed", -1.0, -0.15, 1.0, 0.15) + &box_of("open1", -1.15, 0.0, -0.85, 2.0);
    let w = mg_mdl::walkmesh::Walkmesh::read(text.as_bytes(), WalkmeshKind::Door).unwrap();
    Arc::new(ObjectFaces::of(&w))
}

fn walkable() -> Walkable {
    let mut w = Walkable::with_walks(walks());
    w.place(
        PLACEABLE,
        Some(pwk(1.0, NONWALK)),
        Mat4::from_translation(Vec3::new(15.0, 5.0, 0.0)),
        None,
    );
    w.place(
        DOOR,
        Some(dwk()),
        Mat4::from_translation(Vec3::new(12.0, 2.0, 0.0)),
        Some(DoorState::Closed),
    );
    w.place(
        WALKABLE_PWK,
        Some(pwk(1.0, 1)),
        Mat4::from_translation(Vec3::new(15.0, 8.5, 0.0)),
        None,
    );
    w
}

fn v2(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

fn near(a: Vec2, b: Vec2) -> bool {
    a.distance(b) < 2e-3
}

#[track_caller]
fn wall_of(w: &Walkable, g: &Ground, from: Vec3, to: Vec2) -> Wall {
    let walk = w.segment(g, from, to);
    let wall = walk.wall.unwrap_or_else(|| panic!("{from} to {to}: no wall: {walk:?}"));
    // (Where it stopped is on the walkable side.)
    let spot = w.point(g, walk.to.truncate(), walk.to.z).unwrap();
    assert!(spot.walkable, "{from} to {to}: stopped where none may stand: {walk:?} {spot:?}");
    wall
}

#[test]
fn a_point_is_walkable_by_its_material_its_height_and_the_objects_over_it() {
    let (g, w) = (ground(), walkable());
    let grass = w.point(&g, v2(1.3, 2.7), 0.0).unwrap();
    assert_eq!(
        (grass.height, grass.material, grass.walkable, grass.object),
        (0.0, GRASS, true, None)
    );
    let block = w.point(&g, v2(5.0, 5.0), 0.0).unwrap();
    assert_eq!((block.material, block.walkable), (NONWALK, false));
    // On the block's edge: on both faces, the walkable one taken.
    assert!(w.point(&g, v2(4.0, 5.0), 0.0).unwrap().walkable);
    // Outside the area: no ground.
    assert_eq!(w.point(&g, v2(-0.5, 5.0), 0.0), None);
    assert_eq!(w.point(&g, v2(31.0, 5.0), 0.0), None);
    // The placeable's walkmesh keeps creatures off its square, not its edge.
    let on = w.point(&g, v2(15.2, 4.7), 0.0).unwrap();
    assert_eq!((on.walkable, on.object, on.material), (false, Some(PLACEABLE), GRASS));
    assert!(w.point(&g, v2(16.0, 5.0), 0.0).unwrap().walkable, "its edge");
    // One of a material that walks as well, as the engine has it.
    assert_eq!(w.point(&g, v2(15.0, 8.5), 0.0).unwrap().object, Some(WALKABLE_PWK));
    // The bridge: its deck asked from above, the grass from below.
    let deck = w.point(&g, v2(25.0, 5.0), 1.8).unwrap();
    assert_eq!((deck.height, deck.material, deck.walkable), (2.0, 5, true));
    assert_eq!(w.point(&g, v2(25.0, 5.0), 0.1).unwrap().height, 0.0);
}

#[test]
fn a_walk_stops_at_ground_that_does_not_walk_with_the_edge_s_normal() {
    let (g, w) = (ground(), walkable());
    let wall = wall_of(&w, &g, Vec3::new(1.0, 5.3, 0.0), v2(7.0, 5.3));
    assert!(near(wall.at.truncate(), v2(4.0, 5.3)), "{wall:?}");
    assert!(wall.normal.distance(v2(-1.0, 0.0)) < 1e-4, "{wall:?}");
    assert_eq!(wall.by, Blocker::Ground { material: NONWALK });
    assert!((wall.along - 0.5).abs() < 1e-3);
    let walk = w.segment(&g, Vec3::new(1.0, 5.3, 0.0), v2(7.0, 5.3));
    assert!((walk.to.x - (4.0 - STOP_SHORT)).abs() < 2e-4, "{walk:?}");
    // From the north, its normal points north.
    let wall = wall_of(&w, &g, Vec3::new(5.5, 9.5, 0.0), v2(5.1, 6.0));
    assert!(wall.normal.distance(v2(0.0, 1.0)) < 1e-4, "{wall:?}");
}

#[test]
fn a_walk_crosses_faces_and_tiles_seams_alike() {
    let (g, w) = (ground(), walkable());
    // Across tile 0 under the block, the seam with the turned tile 1 and
    // the seam with tile 2, south of the bridge.
    let walk = w.segment(&g, Vec3::new(0.5, 1.3, 0.0), v2(29.5, 1.1));
    assert_eq!(walk.wall, None, "{walk:?}");
    assert!(near(walk.to.truncate(), v2(29.5, 1.1)) && walk.to.z == 0.0);
    // Along a seam, and along faces' shared diagonals.
    assert_eq!(w.segment(&g, Vec3::new(10.0, 0.5, 0.0), v2(10.0, 9.5)).wall, None);
    assert_eq!(w.segment(&g, Vec3::new(0.0, 0.0, 0.0), v2(3.9, 3.9)).wall, None);
}

#[test]
fn the_area_s_edge_is_a_wall() {
    let (g, w) = (ground(), walkable());
    let wall = wall_of(&w, &g, Vec3::new(28.0, 8.5, 0.0), v2(31.0, 9.0));
    assert_eq!(wall.by, Blocker::Edge);
    assert!((wall.at.x - 30.0).abs() < 2e-3, "{wall:?}");
    assert!(wall.normal.distance(v2(-1.0, 0.0)) < 1e-4, "{wall:?}");
    let wall = wall_of(&w, &g, Vec3::new(13.0, 1.0, 0.0), v2(13.5, -2.0));
    assert_eq!(wall.by, Blocker::Edge);
    assert!(wall.normal.distance(v2(0.0, 1.0)) < 1e-4, "{wall:?}");
    // From outside the area there is nothing to walk on or meet.
    let walk = w.segment(&g, Vec3::new(-2.0, 5.0, 0.0), v2(2.0, 5.0));
    assert_eq!(walk, Walk { to: Vec3::new(2.0, 5.0, 0.0), wall: None });
}

#[test]
fn an_edge_hit_exactly_is_reached_and_a_walk_on_from_it_stops_at_once() {
    let (g, w) = (ground(), walkable());
    let walk = w.segment(&g, Vec3::new(1.0, 5.5, 0.0), v2(4.0, 5.5));
    assert_eq!(walk.wall, None, "{walk:?}");
    assert!(near(walk.to.truncate(), v2(4.0, 5.5)));
    let walk = w.segment(&g, walk.to, v2(6.0, 5.5));
    let wall = walk.wall.expect("the block");
    assert!(wall.along < 1e-3 && near(walk.to.truncate(), v2(4.0, 5.5)), "{walk:?}");
    // And an object's edge alike.
    let walk = w.segment(&g, Vec3::new(17.0, 5.5, 0.0), v2(16.0, 5.5));
    assert_eq!(walk.wall, None, "{walk:?}");
    let wall = w.segment(&g, walk.to, v2(15.0, 5.5)).wall.expect("the placeable");
    assert_eq!(wall.by, Blocker::Object { index: PLACEABLE });
    assert!(wall.along < 1e-3 && wall.normal.distance(v2(1.0, 0.0)) < 1e-4, "{wall:?}");
}

#[test]
fn a_walk_along_a_wall_goes_on() {
    let (g, w) = (ground(), walkable());
    // Along the block's west edge (x 4), and its south edge (y 4).
    assert_eq!(w.segment(&g, Vec3::new(4.0, 1.0, 0.0), v2(4.0, 9.5)).wall, None);
    assert_eq!(w.segment(&g, Vec3::new(1.0, 4.0, 0.0), v2(9.0, 4.0)).wall, None);
    // Along the placeable's north edge (y 6) and the shut door's south
    // face (y 1.85).
    assert_eq!(w.segment(&g, Vec3::new(13.0, 6.0, 0.0), v2(18.0, 6.0)).wall, None);
    assert_eq!(w.segment(&g, Vec3::new(10.5, 1.85, 0.0), v2(14.0, 1.85)).wall, None);
}

#[test]
fn a_corner_met_exactly_has_both_walls_normals() {
    let (g, w) = (ground(), walkable());
    // Into the block's south-west corner (4, 4), from (2, 3): on the
    // corner, the walls x 4 and y 4 met at once.
    let wall = wall_of(&w, &g, Vec3::new(2.0, 3.0, 0.0), v2(6.0, 5.0));
    assert!(near(wall.at.truncate(), v2(4.0, 4.0)), "{wall:?}");
    let both = v2(-1.0, -1.0).normalize();
    assert!(wall.normal.distance(both) < 1e-3, "{wall:?}");
    // The placeable's corner (14, 4), from the south-west: its two edges.
    let wall = wall_of(&w, &g, Vec3::new(13.0, 3.0, 0.0), v2(15.0, 5.0));
    assert_eq!(wall.by, Blocker::Object { index: PLACEABLE });
    assert!(near(wall.at.truncate(), v2(14.0, 4.0)), "{wall:?}");
    assert!(wall.normal.distance(both) < 1e-3, "{wall:?}");
    // A corner met by one of its walls alone: that wall's normal.
    let wall = wall_of(&w, &g, Vec3::new(2.0, 4.5, 0.0), v2(6.0, 4.0));
    assert!(wall.normal.distance(v2(-1.0, 0.0)) < 1e-4, "{wall:?}");
}

#[test]
fn a_door_shut_keeps_creatures_out_and_one_open_where_its_leaf_is() {
    let (g, mut w) = (ground(), walkable());
    let lane = |w: &Walkable| w.segment(&g, Vec3::new(12.0, 0.5, 0.0), v2(12.0, 3.5));
    let wall = lane(&w).wall.expect("the shut door");
    assert_eq!(wall.by, Blocker::Object { index: DOOR });
    assert!(near(wall.at.truncate(), v2(12.0, 1.85)), "{wall:?}");
    assert!(wall.normal.distance(v2(0.0, -1.0)) < 1e-4, "{wall:?}");
    assert!(!w.point(&g, v2(12.0, 2.0), 0.0).unwrap().walkable);
    // Opened (one way): its doorway walked through; its leaf, at x 11,
    // keeps creatures out.
    assert!(w.set_door(DOOR, DoorState::Open1));
    assert_eq!(lane(&w).wall, None);
    assert!(w.point(&g, v2(12.0, 2.0), 0.0).unwrap().walkable);
    let leaf = w.segment(&g, Vec3::new(10.0, 3.0, 0.0), v2(12.0, 3.0)).wall.expect("the leaf");
    assert_eq!(leaf.by, Blocker::Object { index: DOOR });
    assert!(near(leaf.at.truncate(), v2(10.85, 3.0)), "{leaf:?}");
    // Opened the other way: this walkmesh has no faces for it.
    assert!(w.set_door(DOOR, DoorState::Open2));
    assert_eq!(w.segment(&g, Vec3::new(10.0, 3.0, 0.0), v2(12.0, 3.0)).wall, None);
    // Shut again.
    assert!(w.set_door(DOOR, DoorState::Closed));
    assert!(lane(&w).wall.is_some());
    // A placeable is no door.
    assert!(!w.set_door(PLACEABLE, DoorState::Open1));
    assert!(!w.set_door(9, DoorState::Open1));
}

#[test]
fn a_placeable_s_walkmesh_keeps_creatures_out_whatever_its_material() {
    let (g, w) = (ground(), walkable());
    let wall = wall_of(&w, &g, Vec3::new(15.3, 1.0, 0.0), v2(15.3, 9.0));
    assert_eq!(wall.by, Blocker::Object { index: PLACEABLE });
    assert!(near(wall.at.truncate(), v2(15.3, 4.0)), "{wall:?}");
    assert!(wall.normal.distance(v2(0.0, -1.0)) < 1e-4);
    // The one of a material that walks, alike.
    let wall = wall_of(&w, &g, Vec3::new(13.0, 8.5, 0.0), v2(18.0, 8.5));
    assert_eq!(wall.by, Blocker::Object { index: WALKABLE_PWK });
    // Out of one it starts in: not stopped by it, but by another after.
    let walk = w.segment(&g, Vec3::new(15.0, 5.0, 0.0), v2(15.0, 1.0));
    assert_eq!(walk.wall, None, "{walk:?}");
    let wall = w.segment(&g, Vec3::new(15.0, 5.0, 0.0), v2(11.5, 1.0)).wall.expect("the door");
    assert_eq!(wall.by, Blocker::Object { index: DOOR });
}

/// Objects taken out let go of their walkmeshes, and those after them
/// are found at their new places (given twice, or past the end: once or
/// not at all).
#[test]
fn objects_taken_out_let_go_and_the_rest_move_down() {
    let (g, mut w) = (ground(), walkable());
    w.remove_objects(&[PLACEABLE, PLACEABLE, 9]);
    let freed = w.point(&g, v2(15.2, 4.7), 0.0).unwrap();
    assert_eq!((freed.walkable, freed.object), (true, None));
    assert_eq!(w.point(&g, v2(15.0, 8.5), 0.0).unwrap().object, Some(WALKABLE_PWK - 1));
    let wall = wall_of(&w, &g, Vec3::new(12.0, 1.0, 0.0), v2(12.0, 3.0));
    assert_eq!(wall.by, Blocker::Object { index: DOOR - 1 });
    w.remove_objects(&[0, 1]);
    assert_eq!(w.point(&g, v2(15.0, 8.5), 0.0).unwrap().object, None);
    assert!(w.cells.is_empty());
}

/// A walk towards a point far off, or infinitely far, ends at once: the
/// objects it could meet are looked for among those listed, not in every
/// cell of its box (1e5 m away, 6e8 cells of 4 m, took minutes; infinity
/// 4e12).
#[test]
fn a_walk_towards_a_far_point_ends_at_once() {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let (g, w) = (ground(), walkable());
        for to in [Vec2::splat(1e5), Vec2::INFINITY, Vec2::NEG_INFINITY, v2(15.0, 1e3)] {
            let walk = w.segment(&g, Vec3::new(15.0, 1.0, 0.0), to);
            let _ = tx.send((to, walk));
        }
    });
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
    let mut walks = Vec::new();
    while walks.len() < 4 {
        let left = deadline.saturating_duration_since(std::time::Instant::now());
        walks.push(rx.recv_timeout(left).expect("the walks end"));
    }
    // (Straight north from under the placeable, past the area's edge: the
    // placeable, listed in a cell of the walk's box, stops it.)
    let (_, north) = &walks[3];
    let wall = north.wall.expect("the placeable");
    assert_eq!(wall.by, Blocker::Object { index: PLACEABLE });
}

#[test]
fn a_walk_on_a_bridge_keeps_to_it_and_one_under_it_passes() {
    let (g, w) = (ground(), walkable());
    // On the deck (2 m up), north off its side: the edge of the walkmesh
    // at that height.
    let wall = wall_of(&w, &g, Vec3::new(25.0, 5.0, 2.0), v2(25.0, 8.0));
    assert_eq!(wall.by, Blocker::Edge);
    assert!(near(wall.at.truncate(), v2(25.0, 6.0)) && wall.at.z == 2.0, "{wall:?}");
    assert!(wall.normal.distance(v2(0.0, -1.0)) < 1e-4);
    // Along it west, off its end at the tile's side: on, onto tile 1's
    // ground 2 m below (tiles go on into each other at their sides at any
    // height, as the engine walks them); east, off its end at the area's
    // edge: a wall.
    let walk = w.segment(&g, Vec3::new(25.0, 5.0, 2.0), v2(18.0, 5.0));
    assert_eq!((walk.wall, walk.to), (None, Vec3::new(18.0, 5.0, 0.0)), "{walk:?}");
    let wall = wall_of(&w, &g, Vec3::new(25.0, 5.0, 2.0), v2(31.0, 5.0));
    assert!(near(wall.at.truncate(), v2(30.0, 5.0)) && wall.at.z == 2.0, "{wall:?}");
    // From tile 1's ground east into tile 2: onto its ground, the nearer.
    let walk = w.segment(&g, Vec3::new(18.0, 5.0, 0.0), v2(27.0, 5.0));
    assert_eq!((walk.wall, walk.to), (None, Vec3::new(27.0, 5.0, 0.0)), "{walk:?}");
    // Under it, on the grass: across.
    let walk = w.segment(&g, Vec3::new(25.0, 1.0, 0.0), v2(25.5, 9.0));
    assert_eq!(walk.wall, None, "{walk:?}");
    assert_eq!(walk.to.z, 0.0);
}

#[test]
fn a_walk_from_ground_that_does_not_walk_steps_out() {
    let (g, w) = (ground(), walkable());
    // From inside the block, west: out of it, then on.
    let walk = w.segment(&g, Vec3::new(6.0, 6.0, 0.0), v2(1.0, 6.0));
    assert_eq!(walk.wall, None, "{walk:?}");
    // Out of it and back in: stopped where it comes back.
    let wall = w.segment(&g, Vec3::new(5.0, 5.0, 0.0), v2(5.0, 9.0)).wall;
    assert_eq!(wall, None, "out by the north edge, never back: {wall:?}");
    let walk = w.segment(&g, Vec3::new(6.0, 5.0, 0.0), v2(3.0, 5.0));
    assert_eq!(walk.wall, None);
}

/// Sliding along walls into a corner, along an edge, into the door and
/// round the placeable never ends anywhere a creature may not stand, nor
/// past a wall, as a client stepping a frame at a time would move.
#[test]
fn slides_step_by_step_never_pass_a_wall() {
    let (g, w) = (ground(), walkable());
    let walks = [
        // Into the block's corner and along it.
        (Vec3::new(2.0, 2.5, 0.0), v2(0.07, 0.05)),
        (Vec3::new(1.0, 5.0, 0.0), v2(0.08, 0.01)),
        (Vec3::new(6.0, 9.0, 0.0), v2(-0.01, -0.09)),
        // Into the shut door, and the placeable's corner.
        (Vec3::new(12.3, 0.5, 0.0), v2(0.0, 0.07)),
        (Vec3::new(13.0, 3.0, 0.0), v2(0.06, 0.06)),
        // Off the bridge's side and its end at the area's edge.
        (Vec3::new(25.0, 5.0, 2.0), v2(0.05, 0.05)),
        // Into the area's corner.
        (Vec3::new(27.0, 7.0, 0.0), v2(0.08, 0.06)),
    ];
    for (from, step) in walks {
        let mut at = from;
        for frame in 0..400 {
            let next = w.slide(&g, at, at.truncate() + step, 2);
            let spot = w.point(&g, next.truncate(), next.z);
            assert!(
                spot.is_some_and(|s| s.walkable),
                "{from} {step}, frame {frame}: {next} {spot:?}"
            );
            // The straight way between is walkable all along.
            for k in 1..10 {
                let p = at.truncate().lerp(next.truncate(), k as f32 / 10.0);
                let s = w.point(&g, p, at.z);
                assert!(s.is_some_and(|s| s.walkable), "{from} {step}, frame {frame}: past {p}");
            }
            // (Never onto the deck, 2 m up, or off it.)
            assert!((next.z - at.z).abs() < 0.5, "{from}: {at} to {next}");
            at = next;
        }
    }
}

/// The queries by the grids are those of every face and every object,
/// and a walk stops just before what it meets: at points and walks all
/// over the area.
#[test]
fn the_queries_by_the_grids_match_every_face() {
    let (g, w) = (ground(), walkable());
    let mut seed = 0x9E37_79B9_7F4A_7C15u64;
    let mut next = || -> f32 {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1442695040888963407);
        ((seed >> 40) as f32) / ((1u64 << 24) as f32)
    };
    let all: Vec<([Vec3; 3], u32)> = g.faces().collect();
    let objects: Vec<(usize, &Placed)> =
        (w.objects.iter().enumerate()).filter_map(|(i, o)| Some((i, o.as_ref()?))).collect();
    let mut walled = 0;
    for _ in 0..3000 {
        let p = v2(next() * 32.0 - 1.0, next() * 12.0 - 1.0);
        let near = if next() < 0.3 { 2.0 } else { 0.0 };
        let got = w.point(&g, p, near);
        // Every face over p (by brute force), the nearest in height.
        let inside = |c: &[Vec3; 3]| {
            let t = c.map(Vec3::truncate);
            (0..3).all(|k| edge_of(&t, k, p).1 >= -EPS)
        };
        let under = (all.iter())
            .filter(|(c, _)| inside(c))
            .map(|(c, m)| {
                (
                    Face { tile: 0, index: 0, corners: *c, material: *m, ends: Default::default() }
                        .height(p),
                    *m,
                )
            })
            .min_by(|a, b| (a.0 - near).abs().total_cmp(&(b.0 - near).abs()));
        let object = objects.iter().find(|(_, o)| o.covers(p)).map(|(i, _)| *i);
        match (got, under) {
            (None, None) => {}
            (Some(s), Some((z, _))) => {
                assert!((s.height - z).abs() < 1e-4, "{p}: {s:?} {under:?}");
                assert_eq!(s.object, object, "{p}");
            }
            _ => panic!("{p}: {got:?} {under:?}"),
        }
        // A walk from a walkable p a few metres on: stopped short of a
        // wall that is there, or not stopped where all the way walks.
        let Some(s) = got.filter(|s| s.walkable) else { continue };
        let to = p + v2(next() - 0.5, next() - 0.5) * 6.0;
        let walk = w.segment(&g, p.extend(s.height), to);
        let reached = walk.to.truncate();
        let steps = (p.distance(reached) / 0.01).ceil() as usize;
        for k in 0..=steps {
            let q = p.lerp(reached, k as f32 / steps.max(1) as f32);
            let at = w.point(&g, q, s.height);
            assert!(at.is_some_and(|a| a.walkable), "{p} to {to}: {q} on the way: {walk:?}");
        }
        if let Some(wall) = walk.wall {
            walled += 1;
            // (Somewhere in the next 5 mm, ground a creature may not stand
            // on: a corner may be clipped by less.)
            let way = (to - p).normalize();
            let beyond = (1..=10)
                .map(|k| w.point(&g, wall.at.truncate() + way * (k as f32 * 5e-4), wall.at.z))
                .find(|b| !b.is_some_and(|b| b.walkable && (b.height - wall.at.z).abs() < 0.5));
            assert!(beyond.is_some(), "{p} to {to}: {wall:?}: walkable past it");
            assert!(wall.normal.dot(to - p) < 0.0, "{wall:?}");
        } else {
            assert!(near_enough(reached, to), "{p} to {to}: {walk:?}");
        }
    }
    assert!(walled > 100, "{walled} walls met");
}

/// Walks that end a hair past a wall (half, one and a half and three
/// times [`EPS`]: an object's edge, ground that doesn't walk, the area's
/// edge) end where a creature may stand or are stopped, and the next walk
/// on from there is stopped: never through, near the area's origin or
/// 300 m out (where a float's rounding is a fair part of EPS).
#[test]
fn a_walk_ending_a_hair_past_a_wall_never_lets_the_next_through() {
    let near = (ground(), walkable());
    let far = {
        let block = |x: usize, y: usize| {
            if (2..4).contains(&x) && (2..4).contains(&y) { NONWALK } else { GRASS }
        };
        let w = tile(block, false);
        let grid = Arc::new(FaceGrid::of(&w));
        let mut tiles: Vec<Option<GroundTile>> = (0..32).map(|_| None).collect();
        let to = Mat4::from_translation(Vec3::new(305.0, 5.0, 0.0));
        tiles[30] = Some(Ground::place_tile((Arc::new(w), grid), to));
        let mut g = Ground { tiles, width: 32, ..Ground::default() };
        g.settle_bounds();
        let mut q = Walkable::with_walks(walks());
        q.place(
            0,
            Some(pwk(1.0, NONWALK)),
            Mat4::from_translation(Vec3::new(302.0, 2.0, 0.0)),
            None,
        );
        (g, q)
    };
    // (From, the wall's x; walking east along y.)
    let cases = [
        (&near, v2(13.0, 4.5), 14.0),
        (&near, v2(3.0, 5.3), 4.0),
        (&near, v2(29.0, 8.5), 30.0),
        (&far, v2(300.2, 2.3), 301.0),
        (&far, v2(303.5, 5.3), 304.0),
        (&far, v2(309.0, 1.3), 310.0),
    ];
    for ((g, w), from, x) in cases {
        for k in [0.5, 1.5, 3.0] {
            let end = v2(x + k * EPS, from.y);
            let walk = w.segment(g, from.extend(0.0), end);
            let spot = w.point(g, walk.to.truncate(), walk.to.z);
            assert!(spot.is_some_and(|s| s.walkable), "{from} to {end}: {walk:?} {spot:?}");
            let on = w.segment(g, walk.to, v2(x + 3.0, from.y));
            let wall =
                on.wall.unwrap_or_else(|| panic!("{from} to {end}, then on: through {on:?}"));
            assert!(wall.at.x <= x + 1e-3, "{from} {k}: {wall:?}");
            let spot = w.point(g, on.to.truncate(), on.to.z);
            assert!(spot.is_some_and(|s| s.walkable), "{from} {k}: {on:?} {spot:?}");
        }
    }
}

/// A tile (x and y 0 to 10) of rows 2 m across (y), each two halves at
/// x 5 that meet as a builder may have left them:
///
/// - y 0 to 2: a step 1 cm up (each half its own vertices);
/// - y 2 to 4: level, a T-junction (the east half has a vertex at (5, 3));
/// - y 4 to 6: ends 0.97 mm apart (up), which the engine walks across;
/// - y 6 to 8: a pinch (walkable x 0 to 5 at y 6 to 7 and x 5 to 10 at
///   y 7 to 8, `Nonwalk` the other two, all welded: they touch at (5, 7));
/// - y 8 to 10: walkable x 0 to 5 at y 8 to 9 with `Nonwalk` north of it
///   (welded), and east of it a step 1 cm up (x 5 to 10, y 8 to 10).
fn joins() -> Ground {
    let mut faces = Vec::new();
    let mut quad = |x0: f32, y0: f32, x1: f32, y1: f32, z: f32, m: u32| {
        let c = |x: f32, y: f32| Vec3::new(x - 5.0, y - 5.0, z);
        faces.push(WalkFace { corners: [c(x0, y0), c(x1, y0), c(x1, y1)], material: m });
        faces.push(WalkFace { corners: [c(x0, y0), c(x1, y1), c(x0, y1)], material: m });
    };
    quad(0.0, 0.0, 5.0, 2.0, 0.0, GRASS);
    quad(5.0, 0.0, 10.0, 2.0, 0.01, GRASS);
    quad(0.0, 2.0, 5.0, 4.0, 0.0, GRASS);
    quad(0.0, 4.0, 5.0, 6.0, 0.0, GRASS);
    quad(5.0, 4.0, 10.0, 6.0, 0.00097, GRASS);
    quad(0.0, 6.0, 5.0, 7.0, 0.0, GRASS);
    quad(5.0, 6.0, 10.0, 7.0, 0.0, NONWALK);
    quad(0.0, 7.0, 5.0, 8.0, 0.0, NONWALK);
    quad(5.0, 7.0, 10.0, 8.0, 0.0, GRASS);
    quad(0.0, 8.0, 5.0, 9.0, 0.0, GRASS);
    quad(0.0, 9.0, 5.0, 10.0, 0.0, NONWALK);
    quad(5.0, 8.0, 10.0, 10.0, 0.01, GRASS);
    // (The T-junction's east half: three faces, one vertex on its west edge.)
    let c = |x: f32, y: f32| Vec3::new(x - 5.0, y - 5.0, 0.0);
    for corners in [
        [c(5.0, 2.0), c(10.0, 2.0), c(5.0, 3.0)],
        [c(5.0, 3.0), c(10.0, 2.0), c(10.0, 4.0)],
        [c(5.0, 3.0), c(10.0, 4.0), c(5.0, 4.0)],
    ] {
        faces.push(WalkFace { corners, material: GRASS });
    }
    let (min, max) = mg_render::box_of(faces.iter().flat_map(|f| f.corners)).unwrap();
    let w = Walkmesh { faces, min, max };
    let grid = Arc::new(FaceGrid::of(&w));
    let to = Mat4::from_translation(Vec3::new(5.0, 5.0, 0.0));
    let mut g = Ground {
        tiles: vec![Some(Ground::place_tile((Arc::new(w), grid), to))],
        width: 1,
        ..Ground::default()
    };
    g.settle_bounds();
    g
}

/// The engine's way with edges (`engine_walk_query::steps_by_the_engine`):
/// a walk goes on from a face only into one with both ends of the edge,
/// at a step up or down of 1 cm and at a level T-junction it stops, each
/// way, and the next walk on from where it stopped stops at once; ends
/// 0.97 mm apart it walks across.
#[test]
fn faces_go_on_into_each_other_only_across_a_whole_edge() {
    let (g, w) = (joins(), Walkable::with_walks(walks()));
    for (y, z_west, z_east) in [(1.0, 0.0, 0.01), (3.0, 0.0, 0.0), (3.5, 0.0, 0.0)] {
        for (from, to, normal) in [
            (Vec3::new(2.0, y, z_west), v2(8.0, y), v2(-1.0, 0.0)),
            (Vec3::new(8.0, y, z_east), v2(2.0, y), v2(1.0, 0.0)),
        ] {
            let walk = w.segment(&g, from, to);
            let wall = wall_of(&w, &g, from, to);
            assert_eq!(wall.by, Blocker::Edge, "{from} to {to}");
            assert!(near(wall.at.truncate(), v2(5.0, y)), "{from} to {to}: {wall:?}");
            assert!(wall.normal.distance(normal) < 1e-4, "{from} to {to}: {wall:?}");
            // (From where it stopped, on: stopped at once.)
            let again = wall_of(&w, &g, walk.to, to);
            assert!(again.along < 1e-3 && near(again.at.truncate(), v2(5.0, y)), "{again:?}");
            let walk = w.segment(&g, walk.to, walk.to.truncate() - normal * 2e-3);
            assert!(walk.wall.is_some(), "{from} to {to}: past it: {walk:?}");
        }
    }
    // Ends 0.97 mm apart: across, both ways.
    let walk = w.segment(&g, Vec3::new(2.0, 5.0, 0.0), v2(8.0, 5.0));
    assert_eq!(walk.wall, None, "{walk:?}");
    assert_eq!(walk.to.z, 0.0, "{walk:?}: taken as 0");
    let walk = w.segment(&g, Vec3::new(8.0, 5.0, 0.00097), v2(2.0, 5.0));
    assert_eq!((walk.wall, walk.to.z), (None, 0.0), "{walk:?}");
}

/// A walk that ends a hair past an edge no face goes on from (inside the
/// faces' own slack, `EPS`) is stopped at it, so the next walk can't go on
/// from the far side: at the step and at the level T-junction, both ways;
/// and sliding along and into them never crosses x 5.
#[test]
fn a_walk_never_ends_past_an_edge_that_does_not_go_on() {
    let (g, w) = (joins(), Walkable::with_walks(walks()));
    for (y, z_west, z_east) in [(1.0, 0.0, 0.01), (3.0, 0.0, 0.0), (3.5, 0.0, 0.0)] {
        let hairs = [-9e-5, -5e-5, -1e-6, 0.0, 1e-6, 5e-5, 9e-5];
        for (from, hair, beyond, west) in hairs.into_iter().flat_map(|h| {
            [
                (Vec3::new(2.0, y, z_west), v2(5.0 + h, y), v2(8.0, y), true),
                (Vec3::new(8.0, y, z_east), v2(5.0 + h, y), v2(2.0, y), false),
            ]
        }) {
            let first = w.segment(&g, from, hair);
            let next = w.segment(&g, first.to, beyond);
            let kept = if west { next.to.x <= 5.0 } else { next.to.x >= 5.0 };
            assert!(kept, "{from} to {hair}, on to {beyond}: {first:?} {next:?}");
        }
        for (from, step) in [
            (Vec3::new(3.0, y - 0.5, z_west), v2(0.07, 0.03)),
            (Vec3::new(7.0, y - 0.5, z_east), v2(-0.07, 0.03)),
        ] {
            let mut at = from;
            for frame in 0..60 {
                at = w.slide(&g, at, at.truncate() + step, 2);
                // (North of y 4 the rows' halves go on into each other.)
                if at.y > 3.95 {
                    break;
                }
                assert!((at.x < 5.0) == (from.x < 5.0), "{from}, frame {frame}: {at}");
            }
        }
    }
}

/// Random sliding in the step's row (y 0 to 2), both sides of it, and in
/// the T-junction's: no frame crosses x 5 (but north of y 4, where the
/// halves go on into each other).
#[test]
fn random_slides_never_cross_an_edge_that_does_not_go_on() {
    let (g, w) = (joins(), Walkable::with_walks(walks()));
    let mut rng = fastrand::Rng::with_seed(5);
    let mut pressed = 0;
    for run in 0..400 {
        let west = rng.bool();
        let x = if west { 4.0 + rng.f32() } else { 5.001 + rng.f32() };
        let y = 0.2 + rng.f32() * 3.6;
        let z = if !west && y < 2.0 { 0.01 } else { 0.0 };
        let mut at = Vec3::new(x.min(if west { 4.99 } else { 9.0 }), y, z);
        for frame in 0..200 {
            let aim = if west { 0.0 } else { std::f32::consts::PI };
            let way = aim + (rng.f32() - 0.5) * 3.6;
            let step = v2(way.cos(), way.sin()) * rng.f32() * 0.12;
            at = w.slide(&g, at, at.truncate() + step, 2);
            if at.y > 3.9 {
                break;
            }
            pressed += usize::from((at.x - 5.0).abs() < 2e-3);
            let kept = if west { at.x <= 5.0 } else { at.x >= 5.0 };
            assert!(kept, "run {run}, frame {frame}, west {west}: {at}");
        }
    }
    assert!(pressed > 1000, "{pressed} frames against the edge");
}

/// The ends of two faces' edges are one as the engine joins them: each
/// coordinate within 1/1024 m of a whole metre taken as it, equal
/// elsewhere, however near (the engine's outcomes, `welds_by_the_engine`).
#[test]
fn ends_are_one_where_equal_or_on_one_whole_metre() {
    let face = |index: usize, y: f32, z: f32| {
        let corners = [Vec3::new(0.0, y, z), Vec3::new(1.0, y, z), Vec3::new(0.5, 3.0, z)];
        Face { tile: 0, index, corners, material: GRASS, ends: corners.map(snapped) }
    };
    let z = |a: f32, b: f32| face(0, -1.0, a).joined(0, &face(1, -1.0, b));
    let y = |a: f32, b: f32| face(0, a, 0.0).joined(0, &face(1, b, 0.0));
    for (a, b) in [(0.0, 0.00097), (-0.0008, 0.0008), (1.0004, 0.9995), (2.99906, 3.00094)] {
        assert!(z(a, b) && z(b, a) && z(a, a), "{a} {b}");
    }
    for (a, b) in [(0.0, 0.00099), (0.001, 0.0011), (0.5, 0.50001), (1.0009, 1.0011)] {
        assert!(!z(a, b) && !z(b, a), "{a} {b}");
    }
    assert!(y(-1.0008, -0.9993) && y(1.9993, 2.0006));
    assert!(!y(-0.9995, -0.9984) && !y(-0.5003, -0.4997));
}

/// A walk through a vertex: on where faces that walk go on round it (a
/// grid's diagonal), not through a pinch between two walkable faces that
/// touch only there; a corner of a step and `Nonwalk` has both normals.
#[test]
fn a_walk_through_a_vertex_goes_on_only_where_walkable_faces_go_on_round_it() {
    let (g, w) = (ground(), walkable());
    // (Tile 2's grass, 2 m squares split along the other diagonal.)
    let walk = w.segment(&g, Vec3::new(21.0, 9.0, 0.0), v2(29.0, 1.0));
    assert_eq!(walk.wall, None, "{walk:?}");
    let (g, w) = (joins(), Walkable::with_walks(walks()));
    let wall = wall_of(&w, &g, Vec3::new(4.0, 6.0, 0.0), v2(6.0, 8.0));
    assert!(near(wall.at.truncate(), v2(5.0, 7.0)), "{wall:?}");
    let wall = wall_of(&w, &g, Vec3::new(4.0, 8.5, 0.0), v2(6.0, 9.5));
    assert!(near(wall.at.truncate(), v2(5.0, 9.0)), "{wall:?}");
    let corner = v2(-1.0, -1.0).normalize();
    assert!(wall.normal.distance(corner) < 1e-4, "{wall:?}");
}

fn near_enough(a: Vec2, b: Vec2) -> bool {
    a.distance(b) < 1e-4
}

/// What a query costs: a frame's step (7 cm) and a point, on an area of
/// 16 × 16 of these tiles with 400 objects, in microseconds.
#[test]
fn a_query_costs_microseconds() {
    let one = tile(|x, y| if (x + y) % 4 == 0 { NONWALK } else { GRASS }, false);
    let w = Arc::new(one);
    let grid = Arc::new(FaceGrid::of(&w));
    let tiles = (0..256)
        .map(|i| {
            let at = Vec3::new((i % 16) as f32 * 10.0 + 5.0, (i / 16) as f32 * 10.0 + 5.0, 0.0);
            Some(Ground::place_tile((w.clone(), grid.clone()), Mat4::from_translation(at)))
        })
        .collect();
    let mut g = Ground { tiles, width: 16, ..Ground::default() };
    g.settle_bounds();
    let mut q = Walkable::with_walks(walks());
    for i in 0..400 {
        let at = Vec3::new((i % 20) as f32 * 8.0 + 3.0, (i / 20) as f32 * 8.0 + 3.0, 0.0);
        q.place(i, Some(pwk(0.7, NONWALK)), Mat4::from_translation(at), None);
    }
    let n = 20_000;
    let start = std::time::Instant::now();
    let mut stopped = 0;
    for k in 0..n {
        let t = k as f32 * 0.37;
        let p = v2(5.0 + (t * 1.3) % 150.0, 5.0 + (t * 0.7) % 150.0);
        let to = p + v2(t.cos(), t.sin()) * 0.07;
        stopped += usize::from(q.segment(&g, p.extend(0.0), to).wall.is_some());
        std::hint::black_box(q.point(&g, to, 0.0));
    }
    let each = start.elapsed().as_secs_f64() * 1e6 / f64::from(n);
    eprintln!("a step and a point: {each:.2} µs ({stopped} of {n} stopped)");
    // (Unoptimized, on a loaded machine: well under a frame's share.)
    assert!(each < 200.0, "{each} µs");
}

/// A face with no area on a vertex the faces round it share (what
/// `mg_mdl` keeps of a walkmesh's face that names a vertex past the
/// mesh's, for its tree's numbers) changes no point and no walk.
#[test]
fn a_face_with_no_area_changes_no_query() {
    let corner = Vec3::new(-1.0, -1.0, 0.0);
    let (plain, w) = (ground(), walkable());
    for material in [GRASS, NONWALK] {
        let with = ground_with(Some(WalkFace { corners: [corner; 3], material }));
        for i in 0..=60 {
            for j in 0..=20 {
                let p = v2(i as f32 * 0.5, j as f32 * 0.5);
                assert_eq!(w.point(&with, p, 0.0), w.point(&plain, p, 0.0), "{p}");
            }
        }
        // Walks through the vertex, along the edges from it and round it.
        let at = Vec3::new(4.0, 4.0, 0.0);
        for to in [v2(1.0, 1.0), v2(7.0, 7.0), v2(4.0, 9.0), v2(9.0, 4.0), v2(1.0, 7.0)] {
            for from in [at, Vec3::new(1.0, 1.0, 0.0), Vec3::new(3.0, 5.0, 0.0)] {
                assert_eq!(w.segment(&with, from, to), w.segment(&plain, from, to), "{from} {to}");
                assert_eq!(w.slide(&with, from, to, 2), w.slide(&plain, from, to, 2), "{from}");
            }
        }
    }
}
