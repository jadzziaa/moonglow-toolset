---
type: Decision
title: "Presenting to a window: draw after the targets, never resolving the scene into the surface"
description: "Why mg-render's present path (present::Presenter, Screen) draws the resolved picture into the surface texture after render_targets at every sample count, and not by a second resolve, by making the surface the scene's resolve target, or by copy_texture_to_texture."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-29T10:09:14Z }
touches: [crates/mg-render/src/present.rs, crates/mg-render/examples/window.rs]
asks:
  - How does the renderer present to a window surface?
  - Why not resolve the scene straight into the surface texture?
  - "Why was Way::Resolve removed from present?"
  - How are sRGB surfaces handled when presenting?
fingerprint: v2-45693b82787779d7
created: 2026-11-19
author: augustaugur
---
Decided 2026-11-19 (upstream request A6 from Moonglow Client); changed 2026-11-29.
- The scene keeps resolving into Targets.color; the present is a separate last step. Resolving the scene straight into the surface would leave color_view stale: the watch reads targets.color_view (watch.rs look), callers draw overlays into resolve_view after render_targets (Moonglow Viewer's overlay.rs, Moonglow Client's interface), and draw_scene resolves at the end of several passes.
- Since 2026-11-29 one way only: a full-screen triangle that textureLoads color_view, alpha forced to 1, at every sample count. The old Way::Resolve (multisampled targets of the surface's format: a no-draw pass resolving msaa_view into the surface) presented the multisampled picture, so what was drawn into color_view after the scene was lost (Moonglow Client's interface at 4x on Bgra8Unorm), and it read every sample a second time. present::Way was removed; Frame::present_encoded(gpu, encoder) presents in the caller's encoder, one submission. Test: what_is_drawn_over_the_resolved_picture_is_presented.
- Not copy_texture_to_texture: a surface promises only RENDER_ATTACHMENT, and the formats may differ (BGRA vs RGBA).
- sRGB: the renderer writes gamma-space values, so Screen picks a non-sRGB surface format first; an sRGB-only surface gets the values decoded in the draw (round trip within 1 step of 255, tested).
- Tests use a stand-in texture with RENDER_ATTACHMENT | COPY_SRC only; Screen's surface-free part (Fit) is tested headless. On X11 (off-screen display) both Vulkan and GL surfaces offer Bgra8Unorm.
