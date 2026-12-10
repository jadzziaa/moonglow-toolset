---
type: Fact
title: "Objects off walkable ground: engine keeps them, Aurora places on drawn surfaces"
description: "Where the NWN:EE server and Aurora put placeables (and other objects) on non-walkable faces, over tiles with no walkmesh and off the area; why Paint's walkable-only Scatter is stricter than both; the open choices (2026-12-06, br81)."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-06T23:39:36Z }
touches: [crates/mg-corpus-tests/tests/engine_off_walkable.rs, crates/mg-corpus-tests/tests/aurora_off_walkable.rs, "crates/mg-ui/src/paint_mode.rs:ground"]
asks:
  - Can I paint or place placeables on water or other non-walkable ground?
  - Does the game move a placeable whose position is off the walkmesh?
  - Why does Aurora snap an object to the origin when I touch it?
  - Where does Aurora put a placeable placed on water?
fingerprint: v2-eb71cc1b728e5610
created: 2026-12-06
author: augustaugur
---
## Engine (engine_off_walkable, read 2026-12-06)
- Placeables (static or not), waypoints, stores, sounds and items keep their GIT position exactly (GetPosition, < 2 mm): on a DeepWater face, 3 m above it, over a tile with no walkmesh, off the area (x 25 on a 20 m area). None is dropped.
- A creature is moved onto ground it walks on (rock -> grass 1.2 m away; water and off-area -> into the tile with no walkmesh). Over a tile with no walkmesh it stays: the server reads grass (3) at height 0 there (GetSurfaceMaterial / GetGroundHeight).
- Two creatures at one spot push each other ~0.6 m apart, and a creature on a barrel's spot is pushed off its pwk: give each creature its own spot.
## Aurora (captures off-walkable/00..07, aurora_off_walkable)
- Places, pastes and drags placeables on what it draws: on water at -1.0 (ttr01_b20_01's drawn water plane), not the DeepWater walkmesh at -3.4. Moonglow's place/paste/drag/Paint use the walkmesh (-3.4: under the drawn water, invisible).
- Over a tile with no model nothing to hit: no ghost, nothing placed or pasted. A drag into such a tile, or of an object off the area, puts it at (0, 0) (plus the grab offset), height of the surface there: the builders' "snaps to the origin when touched". Properties > OK does not move it.
- Save: refuses an area with creatures off walkable ground; warns "N object(s) rest on non-accessible parts of tiles" for placeables, items, waypoints (not stores, sounds) and saves.
## Moonglow before br81
- Only Paint's Scatter dab and its circle (paint_mode.rs ground(): height_on walkable) are walkable-only. Place (area_point -> Ground::hit any face, else plane z 0 in the area), paste (pasted_places: height any face, else at.z), drag (moved: height/floor_under any face), Row and Fill (any face, else from.z).
- Prototype "any face nearest the brush centre's level": dabs at a tcm02 wall foot went onto the block (7.8) and under the street (3.88), the circle climbed the roof. Prototype "the kind of face under the brush centre" (walked on or not): no spill at walls or shores. Patches were in target/br81 (not committed).
## The owner's ruling "OW-1: A, OW-2: A" (built on br81-paint-off-walkable)
- OW-1: placeables (only: not creatures, waypoints, items, sounds, stores) go on the drawn water's surface for place, paste, drag, Paint, Row/Fill and Drop to Ground. "Water" = a rendered non-aabb mesh of the tile model whose texture/MTR image TXI has `bumpmaptexture shinywater` (`mg_render::is_water`, `Walkmesh::drawn_water`, cached in `Ground`'s water_cache); `Ground::water_over`/`afloat`/`floor_under_afloat`. Over any face kind, as Aurora's -1.0 shows, but only where a walkmesh face lies under the water (its bed): tcm02_b32_01's canal water mesh runs on under the building's block (faces 8.45 m), and counting it there broke paste_height's wall-foot tests (lift 1, a drag to 9.8). Creatures stay on the walkmesh (engine moves them; Aurora refuses to save them off it).
- OW-2: a dab keeps to the kind (walked or not, surfacemat Walk) under the brush centre (`Ground::surface_at`); no walkmesh under the centre -> the plane at the centre's height. The circle uses the same `ground()`. The brush pointer is lifted onto the water (`AreaView::afloat_at`: the ray at the water height), so the circle is centred where the pointer shows, not at the bed's xy.
- No walkmesh: place/paste/Paint on the tile floor at the tile's height (`AreaView::floor_at` = focus_at, else ground_at); a drag keeps its height where let go, never snaps to (0, 0) as Aurora does. A raised tile (Tile_Height > 0) with no walkmesh is untested.
- The position line (view.pointer) is lifted onto the water only while a placeable is to be placed (palette ghost, paste, Paint: `readout_afloat`); with nothing to place it shows the walkmesh (owner's "fix the position line", parent's suggested rule).
- UI tests: crates/mg-ui/tests/app/paint_off_walkable.rs; manual 04-areas "Water and tiles with no walkmesh".
