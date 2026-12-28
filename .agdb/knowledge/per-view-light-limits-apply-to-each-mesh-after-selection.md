---
type: Decision
title: Per-view light limits apply to each mesh after selection
description: How to keep lighting and reflection settings independent across frames while sharing GPU models and texture caches.
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-28T18:14:28Z }
verified:
  - { by: agdb/0.3.0, at: 2026-12-28T18:25:39Z }
  - { by: agdb/0.3.0, at: 2026-12-28T19:08:40Z }
touches: [crates/mg-render/src/lighting.rs, crates/mg-render/src/reach.rs, crates/mg-render/src/renderer.rs, crates/mg-render/src/game.rs, crates/mg-render/src/gpu.rs, crates/mg-render/tests/render/scene_controls.rs]
asks:
  - Why does the second view keep the first light count?
  - Why does truncating a scene lose lights at distant meshes?
  - Why does armor turn transparent when I remove its environment map?
  - Why did the legacy fallback turn gray paint white?
fingerprint: v3-21dd8c2b76a501e0.5914b9f7f8209cb5/375700329656bc20/bc4fbee265d9e1ca.f2d4ac5b9cb58539/3fb870fb7125fcd8/04218fd0ffb515be.6b543149c2226605/e55c3fc16e02a1c5/ff48253bd5fd8d18.378363805a7cada6/d36dd7e51b407abc/58d78053855dfc8c.14b6b0a529d6a716/443fa1cec8f4c194/4a65e061383227b2.6ea45b300488caa0/eec2600df70a5494/eab97842fdb8cb82
created: 2026-12-28
author: august
---
Keep the original scene lights for shadow planning. For shading, scale each cutoff once relative to the multiplier in PointLight before building the grid. Limit each mesh after ranking the lights that reach it. The limit belongs in the reach cache. Both the source lookup and the slot pipeline lookup must distinguish light counts and enhanced mode. In legacy mode the shaders read ambient, diffuse and quadratic attenuation arrays. Clamp total light before multiplying by the base texture. Large sets share a storage binding across the frame. Account for new regions and padding, and count repeated sets only once.

The binding covers the entire buffer, including spare capacity. Cap initial allocations in both paths with Gpu::storage_limit. A 32 KiB limit rejected the initial 64 KiB game buffer and an 8 KiB limit rejected the initial 21 KiB frame buffer. In the lit pair test, a 512-byte limit fell back even at three lights. At 1, 2, 4, 8 and 16 KiB the shader read back 8, 16, 32, 64 and 128 lights respectively. Check Renderer::game_storage_limited after drawing each view. The next frame can fit when the meshes share a light set.

Clearing an object’s map can leave a TXI map active or make a mask act as opacity. Identify the mask before suppressing the map. Clear the environment sample but preserve a polished material’s diffuse share. The built-in shader can ignore the mask directly. Game programs sampling texture zero need its opaque variant, including every stored BC2 or BC3 mip. Water is different. It needs the original mip for clarity and its own binding when suppression is on.
