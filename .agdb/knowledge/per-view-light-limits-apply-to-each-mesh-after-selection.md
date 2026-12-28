---
type: Decision
title: Per-view light limits apply to each mesh after selection
description: How to keep lighting and reflection settings independent across frames while sharing GPU models and texture caches.
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-28T18:14:28Z }
verified:
  - { by: agdb/0.3.0, at: 2026-12-28T18:25:39Z }
touches: [crates/mg-render/src/lighting.rs, crates/mg-render/src/reach.rs, crates/mg-render/src/renderer.rs, crates/mg-render/src/game.rs, crates/mg-render/tests/render/scene_controls.rs]
asks:
  - Why does the second view keep the first light count?
  - Why does truncating a scene lose lights at distant meshes?
  - Why does armor turn transparent when I remove its environment map?
  - Why did the legacy fallback turn gray paint white?
fingerprint: v3-81fc1769f5c90fe0.5914b9f7f8209cb5/76f50f39e6e53d7f/57d762ff87c518de.6b543149c2226605/2537c6d76f78e32e/6fbb75148dcdf7ee.378363805a7cada6/d36dd7e51b407abc/58d78053855dfc8c.14b6b0a529d6a716/ff3ae65a586c5531/14c2dea4629ee7ea.6ea45b300488caa0/ae42297a1ceb1bde/17711a0d76dc94a7
created: 2026-12-28
author: august
---
Keep the original scene lights for shadow planning. For shading, scale each cutoff once relative to the multiplier in PointLight before building the grid. Limit each mesh after ranking the lights that reach it. The limit belongs in the reach cache. Both the source lookup and the slot pipeline lookup must distinguish light counts and enhanced mode. In legacy mode the shaders read ambient, diffuse and quadratic attenuation arrays. Clamp total light before multiplying by the base texture. Large sets share a storage binding across the frame. Account for new regions and padding, and count repeated sets only once.

The binding covers the entire buffer, including spare capacity. Bound the initial allocation as well as growth. A device with a 32 KiB storage binding rejected the original 64 KiB buffer before it filled. Check Renderer::game_storage_limited after drawing each view. The next frame can fit when the meshes share a light set.

Clearing an object’s map can leave a TXI map active or make a mask act as opacity. Identify the mask before suppressing the map. Clear the environment sample but preserve a polished material’s diffuse share. The built-in shader can ignore the mask directly. Game programs sampling texture zero need its opaque variant, including every stored BC2 or BC3 mip. Water is different. It needs the original mip for clarity and its own binding when suppression is on.
