---
type: Decision
title: Start selected placed emitters empty on one draw
description: "How a placed object can build up mist from an empty frame while its debris, neighboring objects and attached effects keep moving."
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-26T18:20:52Z }
verified:
  - { by: agdb/0.3.0, at: 2026-12-26T18:47:23Z }
touches: ["crates/mg-area/src/scene.rs:AreaScene::particles_live_restarting", "crates/mg-render/src/particles.rs:Particles::clear_non_chunk_particles", "crates/mg-render/src/particles.rs:Particles::advance", "crates/mg-area/tests/effects.rs:restarting_a_placed_emitter_keeps_chunks_of_the_same_model"]
asks:
  - Why does mist come back fully formed after I clear the particle simulations?
  - How do I restart the emitters on one placed object without restarting its animation or effects?
  - Why does clearing dust change where the next chunk lands?
  - How can I keep a trail from jumping after a restart?
fingerprint: v3-35b1d99db187362a.7fa288355ac0a799.d8bfaed3144d8641.6904c1769e0b6df7.2b96ba4590c00784
created: 2026-12-26
author: august
---
Removing a simulation triggers the usual 20-second warmup when the model returns. Pass the object's key to `AreaScene::particles_live_restarting` on the draw that should start empty. Keep the same map for subsequent `particles_live` calls. A key outside the simulated set leaves no pending request. Only the placed models see this selection. Attached effects and the particles of a finished effect have separate lifetimes.

Take the current sample before clearing sprites, fractional births and bolts. This anchors trails and consumes the current animation step so that a burst cannot fire again on a second draw.

In a mixed model, sprites and chunks originally took turns drawing random numbers. Resetting even a fractional birth can change every later throw. On the first restart, keep one copy of the original sprite emitters advancing in that order with the chunks. Give the visible sprites their own seed so they do not trace the stones' paths. Further restarts reuse the same copy. A model without chunks needs neither the copy nor the initial warmup on a selected draw.
