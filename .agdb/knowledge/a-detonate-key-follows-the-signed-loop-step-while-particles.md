---
type: Gotcha
title: A detonate key follows the signed loop step while particles age forward
description: Why a reverse loop can fire an Explosion on every frame and how to count a wrap or a repeated sample.
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-23T10:49:45Z }
verified:
  - { by: agdb/0.3.0, at: 2026-12-23T11:06:52Z }
touches: ["crates/mg-preview/src/play.rs:Player::loop_step", "crates/mg-area/src/scene.rs:AreaScene::particles_with", "crates/mg-render/src/particles.rs:crossed", "crates/mg-area/tests/live.rs:detonations_follow_the_direction_of_each_loop"]
asks:
  - Why does an Explosion burst on almost every reverse step and miss its detonate key?
  - What distinguishes a whole loop from a second draw at the same time?
  - Should reverse animation or pause affect emitter particle ages?
fingerprint: v3-0f7b514bdd65d0fa.271b3e88699f2a18.a6edfde102798dd9.57b6764530541efd.a67b6ebeb43300e4
created: 2026-12-23
author: August
---
A fall from 0.5 to 0.375 can be a small backward step or a forward wrap past a detonate key at 0.25. Only the player knows the direction. Keep the signed travel before wrapping, including the idle. A step number lets each simulation distinguish a complete round from drawing the same step again during warmup or pause.

Count a key on arrival, exclude it on departure, and treat zero and length as the same boundary on a loop. As with forward playback, an Explosion has at most one burst per update even if several keys were crossed. Particle motion and age still take elapsed time. Callers without a loop step keep the forward clock.
