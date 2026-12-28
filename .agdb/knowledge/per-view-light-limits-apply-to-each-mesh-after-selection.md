---
type: Decision
title: Per-view light limits apply to each mesh after selection
description: How to keep lighting and reflection settings independent across frames while sharing GPU models and texture caches.
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-28T17:59:20Z }
touches: [crates/mg-render/src/lighting.rs, crates/mg-render/src/reach.rs, crates/mg-render/src/renderer.rs, crates/mg-render/tests/render/scene_controls.rs]
asks:
  - Why does the second view keep the first light count?
  - Why does truncating a scene lose lights at distant meshes?
  - Why does armor turn transparent when I remove its environment map?
fingerprint: v3-0d611933c13fe42b.6b543149c2226605/cf12a3ee5376f2a1/6fbb75148dcdf7ee.378363805a7cada6/d36dd7e51b407abc/58d78053855dfc8c.88ec95f5a77b870f/ed40f4be79967f32/bf7a2368683d84b7.07ea0e4cb1771d65/c0e56b94f9ca2cc4/13d7b48601fef48a
created: 2026-12-28
author: august
---
Keep the original scene lights. Apply the cutoff multiplier once, relative to PointLight’s built-in multiplier, before building the grid. Limit each mesh after ranking the lights that reach it. The limit is part of the reach cache. Both the source lookup and the per-slot pipeline lookup distinguish the preamble’s light count and enhanced mode. The older shaders read ambient, diffuse and quadratic attenuation arrays instead of lightColor.

Clearing an object’s map can leave a TXI map active and can make the remaining alpha act as opacity. Keep the original requests for mask detection. Suppress reflection on the instance. The built-in shader can ignore the mask directly. Programs sampling texture zero need its opaque variant, including every stored BC2 or BC3 mip, without changing the shared image.
