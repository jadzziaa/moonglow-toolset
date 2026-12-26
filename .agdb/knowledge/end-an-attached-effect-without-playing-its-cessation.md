---
type: Decision
title: End an attached effect without playing its cessation
description: "How the object key, effect key and application serial keep ending models and their particle simulations separate."
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-26T13:23:03Z }
touches: ["crates/mg-area/src/live.rs:Live::finish_effect", "crates/mg-area/src/scene/effects.rs:AreaScene::effect_particles", "crates/mg-area/src/scene.rs:SimKey::of_leftover"]
asks:
  - Which call ends a single attached effect without a final burst?
  - Why does cancel_effect leave an object effect running?
  - Can I reuse an effect key while earlier particles expire?
fingerprint: v3-cca25958c1dffa25.53933fbffaa7b6fb.e359790dff6ea3de.5cb4bc49a3abcadb
created: 2026-12-26
author: august
---
An attached effect belongs to the pair of object and effect keys. Beams, flights and locations share the separate key space with no object. Use `Live::remove_effect` for the normal ending animation, `Live::finish_effect` to stop a single attachment without it, and `Live::cancel_effect` to discard an occurrence in the separate key space.

Finishing removes the models and lights immediately. The row stays until the next step so it can send one end notice. Replacing it before that step suppresses the old notice. Keep the same simulations across calls to `AreaScene::particles_live`. The last pose and the old application serial let that draw stop the old emitters and keep their finite particles separate, even when a new application already uses the same keys.
