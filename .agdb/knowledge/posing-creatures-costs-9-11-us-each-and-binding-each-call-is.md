---
type: Fact
title: "Posing creatures costs 9-11 us each, and binding each call is most of the base's"
description: "M0's measure of posing 50, 150 and 300 stock creatures through Composed::instances at 3440x1440, what binding an animation at each call costs, and what it means for M3 (a binding cache first, the draws' encoding as a cost of its own)."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-28T10:21:07Z }
touches: ["crates/mg-preview/tests/previews.rs:posing_stock_creatures_costs_a_frame", crates/mg-render/src/anim.rs, crates/mg-preview/src/compose.rs]
asks:
  - how long does posing a creature take per frame
  - how many animated creatures fit in the 144 fps budget
  - should posing be parallel or cached for an area full of creatures
  - "what does anim::pose_scaled spend its time on"
fingerprint: v2-58bef0b6e97d4f5b
created: 2026-11-28
author: augustaugur
---
- Test: mg-preview `previews` `posing_stock_creatures_costs_a_frame` (ignored, release, `tools/locks.sh hold quiet`), the game's 1582 UTCs spread evenly (300 of them: 65 with parts) and the 349 bodies of parts; each creature at its own phase; 3440x1440, 4x MSAA, game shaders, no tiles, shadows or particles.
- 2026-11-28 (3 runs, quiet): posing about 8.5 us a creature for the game's mix, 11 us for bodies of parts, linear: 300 bodies 3.35 ms posed + 4.2 ms draws encoded (2382 instances) = 7.6 ms, over the 6.94 ms budget before any tiles; 150 bodies 3.3 ms whole.
- The base posed by `anim::pose_scaled` costs 5.3 us, 1.5 us with the `Binding` made once: `Playing::unbound` builds `Nodes::of` (two HashMaps, a lowercased String per node) at each call. So M3's first lever is a binding cache per (model, animation) in Composed (bases and worn parts), before rayon; parallel posing after it only if still needed.
- M1 (sample/instances_posed) timed against M0 in alternate runs in one quiet hold: the same within 0.1 ms.
- M3 (2026-11-28, two runs of 5 rounds alternated in quiet holds; numbers vary about 15% by the run, the order does not): at 300 bodies of parts in M0's test, the binding cache (`Placed::bindings`) took posing from 2.9-3.5 ms to 1.0-1.2 ms; the lights' cache for meshes a node carries (`ReachCache::moving`) took the draws' encoding from 3.3-3.6 ms to 2.7-2.8 ms. The frame is 3.8-3.9 ms (3.3-4.0 on the client's path, `live_creatures_cost_a_frame`), against 6.4-7.8 ms before; rayon was not needed. What is left is about 0.4 us a draw (6,521 draws): wgpu's pass recording, `GameShaders::push`, surfaces, uploads. Only instancing posed meshes with bones in a storage buffer would cut it further.
