//! What Aurora does with placeables off walkable ground: placed, pasted
//! and dragged over water (a face not walked on) and over a tile with no
//! walkmesh. The oracle's captures `off-walkable/NN-step.mod`, made
//! 2026-12-06 in Aurora on the off-screen display (tools/aurora/
//! headless.sh, run-aurora.sh, xdrive.py), from `00-base.mod`, the module
//! `engine_off_walkable` writes (Rural 2 × 2: water at 0..10, 0..10; a
//! tile with no walkmesh at 10..20, 0..10, from `mg_offw.hak` beside the
//! captures; each kind of object in the water, on rock, in the hole, on
//! grass and off the area at x 25, tagged `MGX_<kind><spot><0 on the
//! face, 1 3 m above>`). After each step the module was saved and copied:
//!
//! - 01-placed: an Armoire from the palette clicked onto the water at
//!   (7, 3), another clicked into the hole at (13, 3) (no ghost showed and
//!   nothing was placed). The first save refused: the start location was
//!   off the walkmesh (painted again on the grass), then "This area
//!   contains 4 creature(s) located in invalid locations. Area was NOT
//!   saved!! There were 33 object(s) that rest on non-accessible parts of
//!   tiles." (its Inaccessable Objects window: Creatures, Items,
//!   Placeables, Waypoints; 17 placeables, 8 items, 8 waypoints). The
//!   creatures were deleted; the rest saved with the same warning.
//! - 02-dragged-to-hole: the Armoire dragged from the water into the hole.
//! - 03-dragged-on-water: dragged from where 02 left it to (2.3, 7.6).
//! - 04-pasted: copied (Ctrl+C) and pasted (Ctrl+V, a click) into the
//!   hole (no ghost, nothing pasted) and onto the water at (7.9, 2.6); two
//!   clicks on the Armoire while pasting stacked copies on top of it.
//! - 05-dragged-off-area: `MGX_PO0` (at x 25) dragged 1 m east.
//! - 06-dragged-in-hole: `MGX_PH0` (in the hole) dragged 1 m north-east.
//! - 07-properties-ok: `MGX_PR0` (on rock, a `Nonwalk` face)
//!   Properties, OK.
//!
//! Not captured: a drag on rock or a roof (which surface Aurora takes
//! there). On the water Aurora puts a placeable at -1.0, the height of the
//! tile's drawn water (`ttr01_b20_01`'s `Plane165`), not on its walkmesh
//! (`DeepWater`, 3.4 m under the tile).

use mg_core::{ResRef, ResType};
use mg_module::Module;
use mg_resman::ResKey;
use mg_testkit::aurora_capture;

/// The placeables of a capture's area: tag and position.
fn placeables(capture: &str) -> Option<Vec<(String, [f32; 3])>> {
    let path = mg_testkit::aurora_capture(capture)?;
    let m = Module::open(&path).unwrap();
    let area = ResRef::from_str("offwalkable").unwrap();
    let git = m.gff(&ResKey::new(area, ResType::GIT)).unwrap().unwrap();
    let list = git.root.list("Placeable List").unwrap_or(&[]);
    Some(
        list.iter()
            .map(|p| {
                let f = |l: &str| p.float(l).unwrap();
                let tag = String::from_utf8_lossy(p.string("Tag").unwrap_or_default()).into_owned();
                (tag, [f("X"), f("Y"), f("Z")])
            })
            .collect(),
    )
}

/// The positions of the placeables tagged `tag`.
fn at(placed: &[(String, [f32; 3])], tag: &str) -> Vec<[f32; 3]> {
    placed.iter().filter(|(t, _)| t == tag).map(|(_, p)| *p).collect()
}

fn near(a: [f32; 3], b: [f32; 3]) -> bool {
    a.iter().zip(b).all(|(a, b)| (a - b).abs() < 0.01)
}

#[test]
fn aurora_puts_placeables_on_water_and_takes_them_to_the_origin_off_its_tiles() {
    let _ = aurora_capture!("off-walkable/00-base.mod");
    let step = |n: &str| placeables(&format!("off-walkable/{n}.mod")).expect(n);
    let base = step("00-base");
    // Placed on the water (on its drawn surface); none in the hole. What
    // stood off the walkable ground stays where it was.
    let placed = step("01-placed");
    let armoire = at(&placed, "Armoire");
    assert_eq!(armoire.len(), 1, "{armoire:?}");
    assert!(near(armoire[0], [6.924, 2.904, -1.0]), "{armoire:?}");
    for (tag, p) in &base {
        assert_eq!(at(&placed, tag), [*p], "{tag} kept");
    }
    // Dragged into the hole: to the area's corner, its height kept.
    let a = at(&step("02-dragged-to-hole"), "Armoire");
    assert!(near(a[0], [0.201, 0.447, -1.0]), "{a:?}");
    // Dragged on the water: where it is let go.
    let a = at(&step("03-dragged-on-water"), "Armoire");
    assert!(near(a[0], [2.316, 7.646, -1.0]), "{a:?}");
    // Pasted onto the water, not into the hole (and twice onto itself).
    let a = at(&step("04-pasted"), "Armoire");
    assert_eq!(a.len(), 5, "{a:?}");
    assert!(a.iter().all(|p| p[0] < 10.0), "none in the hole: {a:?}");
    assert!(a.iter().any(|p| near(*p, [7.853, 2.571, -1.0])), "{a:?}");
    // Touched off the area or in the hole: to the origin, on the water
    // there.
    for (n, tag) in [("05-dragged-off-area", "MGX_PO0"), ("06-dragged-in-hole", "MGX_PH0")] {
        let a = at(&step(n), tag);
        assert!(a.len() == 1 && near(a[0], [0.0, 0.0, -1.0]), "{n}: {a:?}");
    }
    // Its properties opened and OK'd: where it was.
    let on_rock = at(&base, "MGX_PR0");
    assert_eq!(at(&step("07-properties-ok"), "MGX_PR0"), on_rock);
}
