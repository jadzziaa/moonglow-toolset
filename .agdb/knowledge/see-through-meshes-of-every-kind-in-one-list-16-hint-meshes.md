---
type: Fact
title: "See-through meshes of every kind in one list; >16 hint meshes in std::sort order"
description: "How the client orders see-through meshes of different kinds (hint, DXT5, MTR, mesh alpha) within a model, static against dynamic, and why >16 hint meshes look reversed."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-28T19:21:47Z }
verified:
  - { by: claude-code/claude-opus-5-5, at: 2026-11-30T12:54:27Z }
touches: ["crates/mg-render/src/renderer.rs:in_client_hint_order", "crates/mg-render/src/renderer.rs:std_sort_order"]
asks:
  - In what order does the client draw see-through meshes of different kinds in one model?
  - Why do more than 16 transparencyhint meshes draw in a strange order?
  - Is a static MTR card drawn before or after other static see-through cards?
  - "Where does Moonglow port libstdc++ std::sort's order?"
fingerprint: v2-f948f376dd5828b0
created: 2026-11-28
author: augustaugur
---
Read 2026-11-28 (client_render batch10: batch10_soft_kinds_in_a_model, batch10_static_against_soft, batch10_see_through_confirmed). The rule was made from 72 pairs (computed 24+24+24); of 13 pairs predicted from it 11 were right, then it was changed for the MTR's two, so the final rule has had no fresh test; only test cards of ours. Pair 16 of batch10_static_against_soft, Shaders off, is read off by the red and as the client's since 2026-11-30 (own water with the hint drawn after); pair 17 is not readable, own water being opaque (deferred, 'Static water and a static card'). The dark card is the gray Moonglow draws a rippled DDS with. Totals: docs/findings.md only.
- All see-through kinds (mesh alpha<1, DXT5 with/without transparencyhint, MTR transparency 1, soft texels) share ONE list: static geometry first by texture alpha mean (bitmap naming an MTR = mean 1), then dynamic objects by origin, farthest first, whatever the kind.
- Within an object: model order, transparencyhint meshes AFTER the others. More than 16 hint meshes go in libstdc++ std::sort order of equal keys (introsort median-of-3 at 1/mid/last + unguarded partition, then insertion sort): 20 equal keys -> [10,19..11,0,9..1]. MTR meshes are never sorted (keep model order).
- The old soft.rs "hint pairs reverse of MTR pairs" reading was a model of >16 hint meshes (simulating n=21/22 gives both pairs reversed). My first prediction (hint/DXT5 reversed) was wrong.
- Moonglow: rank-4 key for ordered draws: static 4<<61|order<<32|far_first; dynamic 4<<61|1<<60|far_first<<24|hint<<16|nth. std_sort_order is a general port, tested on n=2,16,17,20,40 and a mixed 30-key case (Python sim in the session scratchpad matched).
- Grass ordering against statics was NOT read (Moonglow: dynamic, by its own depth).
