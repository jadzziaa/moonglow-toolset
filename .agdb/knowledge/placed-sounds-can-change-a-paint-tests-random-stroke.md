---
type: Gotcha
title: "Placed sounds can change a paint test's random stroke"
description: How to repeat the trees and shrubs in the area_paint screenshots across runs.
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-22T12:40:17Z }
touches: [crates/mg-ui/tests/screens.rs, "crates/mg-ui/src/area_audio.rs:update", crates/mg-ui/src/paint_mode.rs]
asks:
  - Why does seeding fastrand still put shrubs in different places in the paint screenshot?
  - What makes area_paint vary between runs?
  - How do I repeat the same Scatter stroke for a picture comparison?
fingerprint: v3-eef51b88e0464109.eb9a313237520838.e3d7214a77f2a9a0/62c8ba6741ee2f1f/f649d8ffd7a62a21.375b87aeb790c81c
created: 2026-12-22
author: august
---
Set no_placed_sounds in the test window and seed fastrand just before the stroke. Keep the settings local to the test. The paint tool picks a new seed for the next dab from the thread's random stream. The area audio update draws from it too, at intervals that depend on which sounds are due.

In Chapter 1, map_m1q1a, a fixed seed alone still gave different object counts for the same pointer events. The random stream advanced by one extra draw on some frames. With placed sounds off and seed 7, six runs agreed on each dab, row, and fill. The log still shows the current time and the scratch path.
