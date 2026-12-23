---
type: Gotcha
title: Scene depth for post effects and visible samples are different reads
description: How to read the current picture after a dry frame and keep partial foreground edges.
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-23T09:46:48Z }
touches: ["crates/mg-render/src/framebuffer.rs:post_depth", "crates/mg-render/src/renderer/selection.rs:render_targets_with_mask", crates/mg-render/tests/render/frame_data.rs]
asks:
  - Can the water depth copy be sampled by post effects or for object coverage?
fingerprint: v3-88007aac4a7acf2d.54f40257aeba3355.27c87baf8ca3ef44.b94aee3bc4642b34/a84cf46c108d428c/c427252a5f7a5e00
created: 2026-12-23
author: august
---
Water reads a conditional intermediate copy with the bottom row first. Targets::post_depth gives top-first Depth32Float after scene rendering and resolves to the nearest original sample on demand. A resolved depth alone cannot tell how much of the pixel belongs to each object. Renderer::render_targets_with_mask replays the marked mesh draws with their original shaders and compares matching depth samples before resolving to bits. Sample those bits with the raw depth for visible coverage. Reuse one encoder and submit it before drawing the next scene.
