---
type: Gotcha
title: Use horizontal particles to test twosidedtex
description: Why one-sided Billboard_to_World_Z particles can show overhead even if the upright Aligned_to_World_Z probe looks correct.
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-28T06:47:09Z }
touches: ["crates/mg-render/src/particles.rs:Particles::batches_at", "crates/mg-render/tests/render.rs:twosidedtex_shows_the_backs_of_flat_particles", "crates/mg-corpus-tests/tests/client_render.rs:particles_look"]
asks:
  - Why can I see the underside of a one-sided glow above the camera?
  - Does twosidedtex affect Billboard_to_World_Z or Billboard_to_Local_Z?
  - Why are upright particles visible from below with twosidedtex 0?
fingerprint: v3-8d403a1db6ffd505.62204428783a2a6b.3a07036580d93f52.53d863bbd5b701fa
created: 2026-12-28
author: August
---
Aligned_to_World_Z stands upright and turns to the eye, so viewing it from below still shows its front. To expose a back, put the camera between two pairs of flat Billboard_to_World_Z particles and swap the flags in each pair. In the client both lower fronts showed and only the upper particle with twosidedtex 1 showed, whichever side it was on (model research notes B.20a). The particles_look sets worldz-sides and worldz-sides-reversed reproduce that layout.

Judge each World Z particle at its current world height, even if the emitter points down or the particles have moved past the eye. Local Z instead takes its facing from the emitter's transformed XY plane. The GPU test checks both and the upright control with Shaders on and off.
