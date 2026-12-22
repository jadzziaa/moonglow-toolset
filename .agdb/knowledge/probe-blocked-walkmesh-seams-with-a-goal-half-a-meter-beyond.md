---
type: Gotcha
title: Probe blocked walkmesh seams with a goal half a meter beyond the edge
description: "Why welds_by_the_engine and steps_by_the_engine can stop early on the same input, and how to separate a server route from a different weld."
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-22T06:50:41Z }
touches: ["crates/mg-corpus-tests/tests/engine_walk_query.rs:walk_corridors", crates/mg-corpus-tests/tests/engine_walk_query/evidence.rs]
asks:
  - Why does z_beside_1mm sometimes stop at y 23.2 or 23.3?
  - How far across a blocked seam should the engine walker aim?
  - What distinguishes a server path deviation from a WOK or Walkable change?
  - How were the two walkmesh targets and open controls compared?
fingerprint: v3-0441667ce3294bd5.a8d79f9ccfe0efc4.7f6354726a6531f0/06ec6e1aa6291e25/8b53a4b2c637c5f1
created: 2026-12-22
author: August
---
On Dec 22, 2026 the server's z_beside_1mm walker veered from x 45.8 at the first sample and stopped at (46.2, 23.2) through sample 40. The same executable with the same four input hashes passed once alone, then stopped at (45.4, 23.3) with no other server at launch. The latter matches the Dec 13 step_001 deviation in the same lane. Walkable found the y 24 edge each time. The engine's internal reason for selecting a different route remains unknown.

Reused the weld fixture's 8 by 6 area and original WOK with one walker per tile. In each tile start lane 3 at local (5.8, 1.0), heading north. Alternate target y 8.0 or 4.5 by row and reverse the assignments in the paired run. Over five pairs of private-server runs, 13 of 240 far targets stopped short, eight also moving sideways. All 240 near targets stopped at the y 4.0 seam. In one open-lane control pair, local x 1.0, all 48 walkers per target reached that destination. The diagnostic probe logged 16 half-second samples per walker.

For blocked lanes only, send the server walker half a meter across the blocking edge. A wrong weld would let it go beyond the stop tolerance. Keep the query's full original segment, the open goals and all 41 samples, checks on stops, edge normals and tolerances. Both original WOK files compared byte for byte after this change. Preserve the failure capture for any future deviation.
