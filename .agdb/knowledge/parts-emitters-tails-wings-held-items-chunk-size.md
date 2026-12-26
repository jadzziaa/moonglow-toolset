---
type: Decision
title: "Parts' emitters: tails, wings, held items, chunk size"
tags: []
status: stable
generated: { by: trail, at: 2026-11-11T00:00:00Z }
verified:
  - { by: agdb/0.3.0, at: 2026-12-26T07:34:37Z }
  - { by: agdb/0.3.0, at: 2026-12-26T07:49:18Z }
touches: [crates/mg-area/src/scene.rs, crates/mg-corpus-tests/tests/client_render.rs, crates/mg-corpus-tests/tests/client_render/batch4.rs, crates/mg-corpus-tests/tests/client_render/programs.rs, crates/mg-corpus-tests/tests/client_render/readings.rs, crates/mg-corpus-tests/tests/models.rs, crates/mg-corpus-tests/tests/textures.rs, crates/mg-image/src/tga.rs, crates/mg-preview/src/compose.rs, crates/mg-preview/src/creature.rs]
fingerprint: v3-021f5f2aa41a668f.b3e9c5778517152b/766271fc60b8e790/d85e8bec3902f492.59edda8d0c76c98f/bc56b358337a3448/b952b0b3302b552e.9e9461f3c6091895/bb781ba460a3b7f8/2badb8f4ff7884e5.f019fe8cbf74af3e/23cecd1e97da6101/3b1c785d912713e0.1bd8a99e11c38ff5/4105ec3171b75b32/9a1cf45b25215c38.a9a649d8a19dd3cd/08b9d22b5e04cf2f/6ab140731dcbca6c.01b2f74cd5e6a8d3/3090424aa4b0fc30/9fe8a584d4a3698c.9432005aff420f2e/8af6d0e861fa8cde/4ecfb2efe380fdd8.9aae764ff830f224/a2157f676869f281/f676961d993b0cba.b5ab4ab1ebdbec98/7bf0ba601b5c7dbb/646aa622e4126c61
created: 2026-11-11
author: August
description: "Composed::emitting finds every emitting model (base and parts) once; the client picks tail, wing and held-item emitter keys by fixed rules, scales particle size but not speed, and sizes chunks by the model, not the emitter."
asks:
  - "How does the client decide which animation keys a tail, wing or held-item particle emitter uses?"
  - "Why does fx_lavaspurt spurt in the client even though it has no animation matching the requested name?"
  - "My part emitter's particles look the wrong size or speed when scaled; what does the emitter's world scale affect?"
  - "Why is my commoner preview placed without an item closure showing no body, and how do I fix it?"
---
## Decided
- `Composed::emitting(animation, t)` gives every model of a preview that emits (`source` 0 the base, parts from 1), found once at `Composed::new` (`emits()`): area view (`AreaScene::particles_and_chunks`, sims keyed `place + (source << 40)`), the model view (`part_particles`), pictures (`draw_composed`) all loop over it.
- Keys, read in the client (`client_render/part_emitters.rs`, `part_emitters_look`): tail/wings own anim of the asked name, else own `default` (posed by it), else none (geometry); helmet none; held item (attach rhand/lhand/lforearm, item) its `equip` at its end (`held_at`).
- Particle size × the emitter's world scale (`grown_by`), speed not (WING_TAIL_SCALE, scope 253, placeable scope 0 all read). Chunks at the model's own size × that, never the emitter's size (`reading_chunk_size`).
## Tried and ruled out
- "No animation of the name → geometry" alone: `fx_lavaspurt` (geometry 0, keyed in `default`) spurts in the client.
- `vco_mehanfire01` showing nothing is not keys: its emitters are trails (spawntype 1).
## Watch out
- `Reading::new` empties its scratch folder: copy client.png and the log elsewhere before `MG_CLIENT_PICTURES` redraws, or they are gone.
- A still picture at view.time 0 of an emitter keyed from 0 (lavaspurt) throws nothing: run-ahead keeps the time fixed.
- The commoner placed with no item closure has no clothes, so no body: give `instance()` an item lookup.
