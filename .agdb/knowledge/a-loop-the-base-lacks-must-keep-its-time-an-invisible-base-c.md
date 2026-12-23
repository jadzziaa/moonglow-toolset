---
type: Gotcha
title: "A loop the base lacks must keep its time: an invisible base can carry an animated part"
description: "Why mg_preview::play keeps a missing loop's time running, and why stepped poses are compared at the summed float time"
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-28T11:11:00Z }
verified:
  - { by: agdb/0.3.0, at: 2026-12-23T10:14:04Z }
  - { by: agdb/0.3.0, at: 2026-12-23T10:49:35Z }
touches: [crates/mg-preview/src/play.rs, crates/mg-corpus-tests/tests/live_scenes.rs]
asks:
  - Why does the Player keep time for an animation the model lacks?
  - Why did a cat creature freeze when played through Live?
  - Why compare stepped poses at the summed float time instead of 1.3?
fingerprint: v3-c2aff92c403b8f71.3b1de325e9827738/ec3b5d5af4702c4d/e457a3af20492101.82628ab1ccde77bb/30c60feb488d51d5/40c8098169d56f8c
created: 2026-11-28
author: augustaugur
---
Found by the full-corpus run of live_scenes.rs (animated objects M2): a creature whose base model is an invisible creature (invis_cr_030, Tyrants of the Moonsea area052) carrying the visible model (c_cat) as a part has no cpause1 on its base, while the part does and plays it at the area view's clock. M1's Player stood a loop the look lacks at time 0, so through Live the cat froze. Fixed in mg_preview::play: a loop of no length (missing) keeps its time running; a one-shot the look lacks still ends at once. Also: compare stepped poses with the area view at the exact float the steps sum to (13 x 0.1 != 1.3): BioWare keys sit on 1/30 s frames, and 1.3 vs 1.3000001 falls on either side of a key.
