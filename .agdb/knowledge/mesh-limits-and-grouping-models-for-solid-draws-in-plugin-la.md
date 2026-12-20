---
type: Decision
title: Mesh limits and grouping models for solid draws in plugin layers
description: Why the layer caps are unchanged and which timing and coverage tests a new attempt to batch skinned meshes must pass.
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-20T03:50:45Z }
touches: [crates/mg-render/src/batch.rs, "crates/mg-render/tests/render.rs:a_solid_skin_stays_in_order_with_a_narrow_decal", "crates/mg-ui/tests/app/plugin_layers.rs:layer_timing"]
asks:
  - Should plugin layers limit mesh count to meet the frame budget?
  - Why did we leave the layer batching change out?
  - Which decal can a skinned mesh hide when instanced?
  - "How should I time layers with the game's shaders?"
fingerprint: v3-ac61698b3bd2bdf5.da2485d80a6ab9e7/4680220f7bd1bac0/f4fbcbe0b87495ab.e962e2638eee22fc.b93d83e7f0157808
created: 2026-12-20
author: august
---
Measure layer_timing in release under the quiet lock, with the game required. It tests both shader settings. Count the added meshes and check for fallback on every measured frame. At 10,000 placed meshes, 500 goblins cost 2.98 ms of CPU time and 500 tiles 4.01 ms with the game's shaders on a Radeon RX 6950 XT. A mesh cap would rule out some sets within the time.

The December 2026 trials padded each solid skin's posed box by 4 mm with Moonglow's shaders and used whole-model bounds where a square had too many meshes to search. Treat touching model boxes conservatively. Test the decal in both orders and a lifted corner on each surface. A decal can be flat on two axes at the 1 mm batching tolerance. The initial trial moved a 1.6 mm strip past the skin.

The best changes in Moonglow's shaders saved roughly 2.5 ms elapsed for 116 dragons in one pose. The default path slowed down. In the last six clock-matched pairs on 500 tiles the median increase on the device exceeded 3% and elapsed p99 rose by 0.47 ms. Keep the original batcher. Compare device timestamps, full elapsed times and busy areas without layers before revisiting. See the December measurements in docs/deferred.md.
