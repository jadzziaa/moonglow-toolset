---
type: Fact
title: "Engine joins a tile's walkmesh faces by whole edges (1 mm), tiles at any height"
description: "How the NWN:EE server connects walkmesh faces (shared edge ends within about 1 mm, T-junctions and any step block, tiles join at any height) and how to author a .wok to test it."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-29T22:32:44Z }
touches: [crates/mg-area/src/walk/query.rs, crates/mg-corpus-tests/tests/engine_walk_query.rs]
asks:
  - Does the engine let a creature step between walkmesh faces at different heights?
  - Is a T-junction or unwelded vertex in a tile walkmesh a wall for walking?
  - Do tiles join at their edges if their heights differ?
  - How do I write a tile .wok the engine reads for an engine test?
fingerprint: v2-56910aaa1722fbaa
created: 2026-11-29
author: augustaugur
---
## Facts (engine, engine_walk_query.rs steps_by_the_engine and a_stock_t_junction_by_the_engine, 2026-11-29)
- The engine joins a tile's walkmesh faces by EDGES, not by height. A walker crosses from one face to another of the same tile only where both ends of the edge are the other face's, within about 1 mm: separate vertices 0.97 mm apart pass, 0.99 mm and 1 cm (up or down, at z 0 and at z 0.5) block. A welded near-vertical ramp (1 m up over 0.1 m) is walked up and down. A level T-junction blocks (the walker goes round by the shared vertex).
- Tiles join at their square's sides at ANY height: a 1 m seam mismatch was walked up and down. So a bridge deck reaching a tile's side is walked off onto the next tile's ground.
- Every stock tile .wok is ASCII text (#MAXWALKMESH ASCII); the engine builds adjacency itself, so authored ASCII woks in a module are a faithful oracle. Stock tiles do have such walls: 258 level T-junctions between walkable faces and 75 edges with ends under 1 mm apart over 12,469 tile walkmeshes (tcn01_r02_01: street edge vs the raised walk's slope at y -2.902).
- mg_area::walk::Walkable now follows this (Face::joined, WELD 0.98 mm, Walkable::across/around); the old pub STEP = 0.5 m height rule was a guess and was removed.
## Seen, not settled
- CreateObject / JumpToLocation onto a 1.1 m corridor between Nonwalk at the same height put the creature elsewhere (ramp top 1 m up, or left in place); 1.4 m wide, or 0.5 m above the Nonwalk, worked. Placement seems to want clearance; walkers cross the 1.1 m corridors fine.
- A step from -0.09 mm to 0.9 mm (0.99 mm, crossing zero) passed although 0 to 0.99 mm did not: maybe the reader's handling of small negatives. The tests keep values positive.
## How to author a .wok the engine accepts
- ASCII: beginwalkmeshgeom NAME / node aabb NAME_wg / verts / faces (v1 v2 v3 smooth t1 t2 t3 material) / aabb tree lines in pre-order (minx miny minz maxx maxy maxz face, -1 internal) / endnode / endwalkmeshgeom; replace the open-ground tile model's WOK in the module (corridors_wok in engine_walk_query.rs).
