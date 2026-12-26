---
type: Gotcha
title: A detonate key follows the signed loop step while particles age forward
description: "When an explosion fires, including the start of a loop, a reverse step, a wrap, and a repeat sample."
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-23T11:09:55Z }
verified:
  - { by: agdb/0.3.0, at: 2026-12-23T11:06:52Z }
  - { by: agdb/0.3.0, at: 2026-12-26T18:20:51Z }
touches: ["crates/mg-preview/src/play.rs:Player::loop_step", "crates/mg-area/src/scene.rs:AreaScene::particles_with", "crates/mg-render/src/particles.rs:crossed", "crates/mg-area/tests/live.rs:detonations_follow_the_direction_of_each_loop"]
asks:
  - Why does an Explosion burst on almost every reverse step and miss its detonate key?
  - What distinguishes a whole loop from a second draw at the same time?
  - Should reverse animation or pause affect emitter particle ages?
  - Why did the detonate key at zero fail to fire on restart?
fingerprint: v3-0f7b514bdd65d0fa.efe64604963fb47a.5d6a7782c02739ba.6345c8a2bf95e115.fdb647139669c6f2
created: 2026-12-23
author: August
---
A fall from 0.5 to 0.375 can be a small backward step or a forward wrap past a detonate key at 0.25. Only the player knows the direction. Keep the signed travel before wrapping, including the idle. A step number lets each simulation distinguish a complete round from drawing the same step again during a pause.

Count a key on arrival, exclude it on departure, and treat zero and length as the same boundary on a loop. As with forward playback, an Explosion has at most one burst per update even if several keys were crossed. Particle motion and age still take elapsed time. Callers without a loop step keep the forward clock.

At play, restart, or a change from the queue, include the new starting time once. The simulation can still hold a sample from another interval. Measure from that starting time to avoid inventing a full wrap on the first short step. Warm a fountain at a fixed pose. Consume the loop step only on the visible update or a burst at zero dies during warmup. Treat a finite key just past the end as an endpoint. The six detonate keys found in the base game are all at zero.
