---
type: Gotcha
title: A beam needs two current poses even between lightning strikes
description: How beam hooks follow offscreen actors and how flight and particle clocks start with a new occurrence.
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-23T09:46:01Z }
touches: ["crates/mg-area/src/scene.rs:AreaScene::step_seen", "crates/mg-area/src/scene/effects.rs:AreaScene::step_effects", "crates/mg-render/src/particles.rs:Particles::update_with_beam", "crates/mg-area/src/live.rs:Live::reset"]
asks:
  - Why does a beam stay behind when an endpoint moves offscreen?
  - How can both ends follow their hooks without rolling a new bolt each frame?
  - Why does a new projectile vanish after a long frame or inherit an old trail?
fingerprint: v3-35d1689d7cd43cd7.3fc8edb5a5ee52b7.370c6b8b9df5937e.5e32d8dee174f575.1d0bde312cfdd8fd
created: 2026-12-23
author: August
---
Lightning keeps its struck points in world space until the emitter delay expires. Updating a reference node alone leaves a held bolt behind. Pose both endpoint objects even outside the view, read each hook after playback and move the existing points by the two endpoint displacements interpolated by subdivision index. This preserves interior jitter until the next strike. Ordinary lightning keeps its authored reference and radius.

A new flight starts on its first step at age zero. The frame that brought the request may already be longer than the flight. Exclude it from movement, animation and particle simulation. Effects can reuse a key and a cached model before the next particle draw, including after reentering the same area. Give each application a serial and keep that counter through reset so a fresh launch cannot draw a previous trail.
