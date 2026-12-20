---
type: Decision
title: Plugin layers already share the pose at rest
description: Four runs measured how much repeated placement costs and why retaining layer instances would save little.
tags: []
status: stable
generated: { by: codex/gpt-6.3-astra, at: 2026-12-19T16:36:04Z }
touches: ["crates/mg-preview/src/compose.rs:sampled", "crates/mg-area/src/scene/effects.rs:placed_models", "crates/mg-ui/src/layers.rs:placed", "crates/mg-ui/tests/app/plugin_layers.rs:layer_timing"]
asks:
  - Does placed_models copy all the node matrices on each frame?
  - Should the area view cache the instances of a plugin layer?
  - Why does a layer of repeated models slow the area view?
fingerprint: v3-736b19db62d92da2.80dcde5b043e1440.4775891379d09b4c.c885723151096c12.eb53ffd42c910cbd
created: 2026-12-19
author: august
---
An area layer puts each piece at rest. Composed::sampled holds this pose in start_pose. The instances share the same reference-counted matrices. When investigating the cost, count the distinct pose pointers before planning a second cache.

On December 19, 2026 four isolated release runs, two per shader setting, turned the 3440 by 1400 area view for 240 frames after 30 warmup frames. For a single repeated model all instances shared one pose, including all 116 dragons. The empty view drifted 0.01–0.02 ms. In a separate loop of 2048 calls per stage, replacing placement and instance construction with a clone saved 24–32 microseconds for 250 tiles, 49–62 for 500 tiles and 11–15 for 116 dragons. That covered at most 1.7 percent of the extra CPU time at those steps. The renderer took 94–98 percent. Those fractions describe the renderer before the later batching trials.

Keep placement live. Retaining these instances would have to follow the model selection, visibility, resource loads, shadow switch and a dragged object’s current attachment point. Recheck if layer poses start advancing with time or if a different workload puts placement among the large costs.
