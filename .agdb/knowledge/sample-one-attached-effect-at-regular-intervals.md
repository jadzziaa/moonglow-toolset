---
type: Decision
title: Sample one attached effect at regular intervals
description: "How to keep a moving emitter's trail stable when drawing the same interval in smaller steps, without slowing the host or changing other emitters."
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-29T00:12:53Z }
touches: ["crates/mg-area/src/live.rs:Live::set_effect_particle_step", "crates/mg-area/src/scene/effects/sampling.rs:Clock::step", "crates/mg-area/src/scene/effects.rs:AreaScene::effect_particles", "crates/mg-render/src/particles.rs:Particles::update_sampled"]
asks:
  - How can I give one attachment a fixed particle step?
  - Why does a moving fountain look dimmer at smaller draw intervals?
  - "Can two cameras share effect animation without consuming each other's particles?"
fingerprint: v3-49ab34d32e545fcc.6333647cdc9c744d.a951c4e44770cdfc.8bdfdfb6010ee155.ab2dd8e525cb5c46
created: 2026-12-29
author: august
---
A moving emitter creates its particles at the position sampled at each update. Splitting one update can spread births over several points and reduce the brightness where they overlapped. Changing the interval for the entire area also changes other simulations. Placement restarts only address placed models.

After AreaScene::apply_effect, opt in with Live::set_effect_particle_step(host, effect, true). Every new application starts in ordinary mode. Give step and particles_live or particles_live_restarting their normal elapsed seconds. Retain each view's simulation map. An additional camera draw uses zero elapsed seconds. The sampled player advances through the animation sequence at 30 Hz. The ordinary player still drives the live pose and lights. A single step can replay up to eight seconds, using the latest hook orientation and interpolating its position. Only a short history of earlier draws is kept.

If an effect ends between samples, existing simulations consume their remaining births before they stop. Each simulation tracks its own playback sample. An empty or closed view cannot release a trail in another view. The application serial separates those particles from another effect with the same keys. The authored moving fountain in the area tests covers onset, loops, long updates, finishing and fresh applications.
