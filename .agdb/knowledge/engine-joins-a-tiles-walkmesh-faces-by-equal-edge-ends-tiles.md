---
type: Fact
title: "Engine joins a tile's walkmesh faces by equal edge ends; tiles at any height"
description: "How the NWN:EE server connects tile walkmesh faces (both edge ends equal, whole metres snapped within 1/1024 m, never by height), what was ruled out, and how Walkable follows it."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-29T22:48:32Z }
touches: [crates/mg-area/src/walk/query.rs, crates/mg-corpus-tests/tests/engine_walk_query.rs]
asks:
  - Does the engine let a creature step between walkmesh faces at different heights?
  - Is a T-junction or unwelded vertex in a tile walkmesh a wall for walking?
  - How near must two walkmesh vertices be for the engine to weld them?
  - How do I write a tile .wok the engine reads for an engine test?
fingerprint: v2-1f5e16046c9128b1
created: 2026-11-29
author: augustaugur
---
## Facts (engine_walk_query.rs: steps_, welds_, a_stock_t_junction_, a_stock_hair_by_the_engine; 29 Nov 2026)
- A walker crosses between two faces of one tile only over an edge whose BOTH ends are both faces'. Height and slope play no part: a 1 cm step (up or down) and a level T-junction block, a welded ramp 1 m over 0.1 m passes both ways.
- Two ends are one when equal after this: a coordinate within about 1/1024 m of a WHOLE METRE (0.97 mm yes, 0.99 mm no) is that metre. Elsewhere exact equality: 0.01 mm at z 0.5 blocks, 1 micrometre blocks in stock tds01_s15_01. Seen in y and z; x assumed.
- Tiles join at their sides at any height (1 m seam, both ways). Two faces beyond a seam: untested, Walkable takes the nearest in height.
- The game's .wok opened (two) are ASCII and a probe found no binary faces in 12,468, so all are taken to be text the engine joins, so a .wok of ours in a module (corridors_wok) is a faithful probe.
- Walkable does this (snapped, Face::joined, across, around, keeps); faces are placed by their snapped corners.
## Ruled out (do not retry)
- Height threshold (the query's old STEP 0.5 m: a guess). Nearness under 1 mm: fitted early probes at z 0 only. Same 1/512 m cell and within 1.7 mm: fitted 14 probes, failed 8 of 12 new ones. The whole-metre rule was predicted before 12 new probes: 12 of 12. Probing only near 0 is what misled.
## Watch out
- A level unconnected edge can be tunneled: a walk ending within EPS of it starts the next on either face. keeps() stops it; point().walkable cannot show it (both sides walk).
- CreateObject into a 1.1 m corridor sometimes moves the creature; unexplained.
