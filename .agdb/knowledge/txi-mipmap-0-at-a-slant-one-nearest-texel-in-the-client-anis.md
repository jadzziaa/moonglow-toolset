---
type: Fact
title: "TXI mipmap 0 at a slant: one nearest texel in the client, anisotropy on"
description: "What the game client's anisotropic filtering does to a texture with TXI filter 0 or mipmap 0 at an oblique angle, and how its pixels differ from Moonglow's."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-01T20:05:18Z }
touches: [crates/mg-corpus-tests/tests/client_render/slant_run.rs]
asks:
  - "Does the client's anisotropic filtering soften a mipmap 0 texture at an oblique angle?"
  - "Do Moonglow's nearest pixels match the client's exactly?"
  - Why has Moonglow no anisotropy with nearest?
  - How do I build a scene of cards tipped to the camera?
fingerprint: v2-1594ff8b96df350a
created: 2026-12-01
author: augustaugur
---
slant_run, one client run 2026-12-01: one nearest texel (P) on every card with filter 0 or mipmap 0 at 60 and 75 degrees and on X75 (predicted linear near there, wrong); controls show anisotropy acts. So wgpu refusing anisotropy with nearest costs nothing. Same class, not same pixels: 3,254 of 84,420 take the neighbor texel, all within 0.110 texel of a border, none of 45,743 at 0.12 or more (bound set after the maximum was seen); Moonglow equals the calculated nearest texel at every pixel. Rounding is inferred. A quad whose ratio along/across is wanted is tipped by slope(): 1/depth linear in x. Ties on this scene: a distance to a border in texels is always small at 6.6 texels a pixel (under 0.5), so compare with all pixels' distances.
