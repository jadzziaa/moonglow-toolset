---
type: Gotcha
title: Fallback water binds the real ripple texture for opacity and eviction
description: "A made-up texture name once let visible water go stale. The fallback now draws gray in WGSL and samples the smallest real mip, so its material key needs no suffix or special eviction logic."
tags: []
status: stable
generated: { by: codex/gpt-6.3-astra, at: 2026-12-19T07:12:28Z }
touches: [crates/mg-render/src/renderer/kept.rs, crates/mg-render/src/shader.wgsl]
asks:
  - Why did a water tile blink after 30 seconds?
  - What happened to LOST_SUFFIX and texture_of in the stale texture cache?
  - Why sample a DDS at the center when drawing its ripple in gray?
fingerprint: v3-e35d11fceef66faa.825c04886165bd8f/66fbb4119cf751e0/13359ffb920c650c.491eb5b68da80a7c
created: 2026-12-05
author: augustaugur
---
Moonglow once bound a synthetic gray image under the texture's name plus LOST_SUFFIX. When cached draws stopped asking for the base texture, eviction missed the association, freed the visible texture under memory pressure and left the gray bound. A stopgap stripped the suffix from every lookup. On December 19, pair 17 in batch10_static_against_soft showed that this opaque gray also hid a red card under the water. The fallback now binds the real DDS by its ordinary name, draws the flat RGB in WGSL, and blends using the alpha at the center of the smallest mip. This keeps per-image accounting, eviction and the normal material key in agreement. See the render tests moonglow_s_own_water_keeps_its_texture_while_drawn and moonglow_s_own_water_draws_a_lost_ripple_in_its_gray. Shaders on still uses fswater unchanged.
