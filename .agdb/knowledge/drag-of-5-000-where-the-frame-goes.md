---
type: Fact
title: "Drag of 5,000: where the frame goes"
description: "A drag of all 5,000 selected costs about 1.1 ms over one: AreaView::dragged 0.8 ms (a third the walk over objects, the rest ground heights and lifts), posing the copy 0.1, boxes 0.1; fixed parts were a SipHash lifts map, the middle computed for moves, and the linear face scan in Ground::height."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-28T19:24:06Z }
touches: ["crates/mg-ui/src/area_view.rs:dragged", "crates/mg-ui/src/area_view.rs:moved", "crates/mg-area/src/walk.rs:FaceGrid"]
asks:
  - Why is dragging thousands of objects slow?
  - "How was the drag of 5,000 attributed when eu-stack showed nothing?"
  - "What does Ground::height cost?"
fingerprint: v2-74e87b72f78a746b
created: 2026-11-28
author: augustaugur
---
eu-stack samples (0.3 s each) rarely landed in the drag; Instant timing around viewport()'s parts (dragged/pose_kept/boxes/scene_hiding/render_targets), printed per 60 drag frames, attributed it: dragged 1043 us at 5,000 vs 3 at one. An env switch skipping height and lifts gave 327 us (the bare walk, cache misses over AreaObject). Fixes: middle() only for Drag::Turn (Spin becomes Turn first), lifts a Vec by place with the (kind,index) checked, Ground's per-tile-model FaceGrid (about 4 faces a cell, at most 32 a side, faces listed 2 mm past their box) used by height/height_on. Quiet pairs: +1283..+1479 -> +840..+1253 us. Instrumentation removed before committing.
