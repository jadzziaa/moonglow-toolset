---
type: Fact
title: "The see-through order's fresh client test"
description: "What the fresh test of the see-through draw order settled, what it did not, and why row 11 reads neither"
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-01T16:31:18Z }
touches: ["crates/mg-render/src/renderer.rs:see_through_order"]
asks:
  - Has the see-through draw order had a fresh client test?
  - Which alpha mean does a static mesh with an MTR take?
  - Why did row 11 of see_through_fresh read neither?
  - Is the order of see-through textures of one mean known?
fingerprint: v2-fafa2b95c7646488
created: 2026-12-01
author: augustaugur
---
One client run, 2026-12-01 (client_render see_through_fresh), predictions committed before it: 7 of 10 tests as the rule, on pairs it was not made from. A static mesh whose bitmap names an MTR, with an image of the bitmap's own name beside it, goes by that image's alpha mean, not by 1 and not by texture0's. A second run (see_through_mtr, the same day) showed it for an MTR that names its own image, names none, or has no transparency; Moonglow follows it (renderer.rs, own_image_mean). Not covered: TXI alphamean, TGA, PLT, DXT1, shiny water, a dynamic holder. Dynamic alpha against static water read neither: two of four overlaps fail the mixed rule. Our own picture there is drawn with fog: false, so the rule's limits were never tried under fog (that fog is the cause is inferred). Ties of one mean stay untested. Stock: of 7 MTRs 6 have an image of their name; only tileset tti01's ice is see-through (161 meshes).
