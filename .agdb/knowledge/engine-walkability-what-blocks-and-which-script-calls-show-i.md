---
type: Fact
title: "Engine walkability: what blocks, and which script calls show it"
description: "How the NWN:EE server decides walkable ground (tile Walk column, objects' walkmeshes whatever their material) and which script calls reflect it (JumpToLocation yes, GetSurfaceMaterial/GetGroundHeight tiles only), from engine_walk_query."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-29T16:37:23Z }
touches: [crates/mg-area/src/walk/query.rs, crates/mg-corpus-tests/tests/engine_walk_query.rs]
asks:
  - Does a placeable walkmesh (pwk) with a walkable surface material still block creatures?
  - Which NWScript call tells whether a point is walkable for an engine test?
  - Does GetSurfaceMaterial or GetGroundHeight see placeable or door walkmeshes?
  - "Why did my engine test's jump reports show the next jump's position?"
fingerprint: v2-c06bb56bd4ee080a
created: 2026-11-29
author: augustaugur
---
## Facts (engine, engine_walk_query.rs, read 2026-11-29)
- An object's walkmesh (pwk, dwk of the door's state) blocks whatever its faces' material: a pwk square of Dirt (Walk 1) is gone round and jumped off exactly like Nonwalk (7). So mg_area::walk::Walkable takes every object face as blocking; only tile faces go by surfacemat.2da Walk.
- GetGroundHeight / GetSurfaceMaterial read tiles only (under a pwk or locked door: the tile's ground). GetSurfaceMaterial returns 0 on Nonwalk faces (heights there still right), and 0 / -6.0 off the area. Over 6,626 grid points on random ttr01 tiles both matched Walkable::point exactly otherwise.
- JumpToLocation is the clean point-walkability oracle: onto walkable ground the creature stays (< 1e-5 m), onto unwalkable it is put 0.6 to 1.3 m off (2.1 m out of a 4 m square). CreateObject does not move a creature on open ground (older note), but does in a corridor 1.1 m wide between Nonwalk (see the note on how the engine joins walkmesh faces).
- An open door's leaf blocks where it swung (dwk open1 or open2 mesh); the other state's spot is free. ActionOpenDoor with no opener opened nw_door_ttr_01 as open2. Client must tell 50 (open1) from 51 (open2) to pass set_door the right state.
- Jumps chained (each report starts the next) instead of a fixed clock: clean and quicker.
- A walker sent through a locked door stops 0.11 m before the dwk face (y 24.74 vs face 24.85): creatures keep their own distance; the exact stop point of a drive is not something the server can show without a client.
## Watch out
- Jumps 0.6 s apart with a report 0.4 s after each: a report logged the NEXT jump's landing (server ticks coarse). 1.0 s apart, report at 0.5 s, was clean.
- run.values(tag) matches any line containing the tag: MG_O also matched MG_OPEN. Use tags that aren't prefixes of each other.
- LineOfSightVector follows surfacemat LineOfSight, not Walk (rows 2, 8, 18 differ): not a walkability oracle. GetIsLocationValid doesn't exist.
