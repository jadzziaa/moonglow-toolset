---
type: Fact
title: Kept particles by flag (inherit vs inherit_local); a fired effect model stands 3 s after its impact
description: "How the client moves inherit and inherit_local particles under animated nodes, how long fired effect models stand, and when particles outlive their model; with the two M4 misreadings and why."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-28T15:57:28Z }
touches: [crates/mg-render/src/particles.rs, crates/mg-area/src/scene/effects.rs, crates/mg-area/src/live.rs]
asks:
  - why did the elemental shield ring draw as two blobs
  - do inherit particles turn with an animated parent node
  - how long does a fired visual effect model stay after its impact
  - "do an effect's particles outlive its model when it is removed"
fingerprint: v2-a40437bf7f38c73d
created: 2026-11-28
author: augustaugur
---
Client batches 7 and 8 (2026-11-28; client_render reading_kept_particle_flags, reading_fired_effect_lifetimes):
- inherit (0x40): particles in the emitter's space, turning with a node an animation moves (the shield's ring shows two spots going round). inherit_local (0x100): in the model's space, not moved by the node (even ring). Both go with a moving object; neither = world (left behind). Text or Moonglow-compiled binary alike. Both flags: not read; Moonglow takes inherit. Code: Particles::update moves inherit_local particles back by node_pose.inverse()*last_node.
- A fired model (at a location, or F/P, or a D row as instant on an object) plays its impact, then stands HELD at its last frame (duration not played, emitters still birthing; the shield's dummy stops so particles gather in two still spots) 3.0 s (FIRED_HOLD; 2.9-3.0 s timed by a clock stick in the picture, reading_fired_effect_clock), then goes WITH its particles. A model removed without cessation goes at once with its particles. Removed with cessation: the shield's particles were seen 1.4-2.4 s after, past the 1 s cessation, so Moonglow lets them live out as a Leftover (SimKey::of_leftover, Particles::stop). EffectEnded fires when the last model goes (owner's ruling).
- Misreadings to avoid: the shield's flame ring is a mesh (Cylinder02); only the yellow is particles. Batch 3 read three flags as alike (they were not). M4 read fired models as gone after impact and particles as living out, because picture times were from the first picture, not the effect; time readings from the effect itself (fire periodically, slide a kept stick with a long linear impact as a clock in the picture, and skip pictures the log marks "(again)").
- The area picture harness (render_area MG_PARTICLES) holds the objects' clock, so byte-identical pictures only prove still emitters untouched.
