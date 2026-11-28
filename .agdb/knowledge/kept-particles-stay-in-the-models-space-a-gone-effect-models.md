---
type: Fact
title: "Kept particles stay in the model's space; a gone effect model's particles live out"
description: "How the client moves inherit/inherit_local particles under animated nodes and what happens to a fired or removed effect model's particles, and how Moonglow matches both."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-28T15:23:35Z }
touches: [crates/mg-render/src/particles.rs, crates/mg-area/src/scene/effects.rs, crates/mg-area/src/live.rs]
asks:
  - why did the elemental shield ring draw as two blobs
  - do inherit particles turn with an animated parent node
  - "what happens to an effect's particles when its model is removed"
  - how long does a duration visual effect applied as instant to an object last
fingerprint: v2-051e8aedd81c07db
created: 2026-11-28
author: augustaugur
---
Client batch 6 (2026-11-28, reading_effect_particles_and_instants): particles with inherit (0x40) or inherit_local (0x100) go with the OBJECT as it moves (a running bandit keeps its ring) but not with the node an animation moves (batch 3: the shield's ring, whose dummy turns, trails all round with either flag or neither). With both flags 0 they stay in the world. Moonglow had stored kept particles in the emitter's space, so they turned with the dummy (two blobs).
Fix: EmitterSim.last_node; in Particles::update, when pose[node] changed, kept particles (life >= 0; a looping Single is excluded) are moved by node_pose.inverse() * last. A still emitter is untouched, so pictures without animated kept emitters stay byte-identical (checked). Scan: 794 kept emitters on animated nodes in 267 install models (creatures via root motion, effects; at rest plc_cndl02/04, px2_f06, px2_g01, five tiles' animloop01).
Leftovers (owner's ruling): EffectEnded fires when the effect's last model goes, as before; the model's particles are re-keyed (SimKey::of_leftover), stopped (Particles::stop: no births, loops and bolts cleared) and drawn until none live (LEFTOVER_LONGEST 30 s). remove_effect does not cut them. Live::leftovers counts them.
Also read: a D row applied to an object as DURATION_TYPE_INSTANT lasts about 3 s whatever its animations (not modeled; the API takes no duration type).
