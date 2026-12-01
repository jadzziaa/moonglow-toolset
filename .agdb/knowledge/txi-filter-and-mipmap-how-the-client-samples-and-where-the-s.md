---
type: Fact
title: "TXI filter and mipmap: how the client samples, and where the sampler sits"
description: "How the game client filters a texture by its TXI filter and mipmap, which TXI counts behind an MTR, and what Moonglow does of it."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-01T16:19:44Z }
touches: [crates/mg-render/src/renderer.rs, crates/mg-corpus-tests/tests/client_render/filter_run.rs]
asks:
  - What does TXI filter 0 or mipmap 0 do to a mesh in the game?
  - Which TXI gives filtering when the bitmap names an MTR?
  - "Why is a material's sampler in the material key?"
  - How do I make a client card scene whose cards tell their textures apart?
fingerprint: v2-1af11bc8f4b73aa5
created: 2026-12-01
author: augustaugur
---
Read from the client (filter_run, 2026-12-01): `filter 0` nearest near and far, of the nearest level; `mipmap 0` alone linear near, NEAREST far on level 0 (predicted linear, wrong); emitters and DDS alike; an image behind an MTR by the IMAGE TXI (a cut-out goes by the MTR name TXI: the two differ). Alpha 51 is cut on world meshes. Moonglow keeps one sampler a material (first texture, as clamping): `Filtering` in the MaterialKey, and `material_content` hashes a linear one as before so draw order and pictures stay. wgpu refuses anisotropy with nearest. Gotchas of the scene: white area ambient over self-lit cards clamps (use ambient 0); on this card a level of 2.29 blends 91/9, not 70/30, so 5.6 texels a pixel; give each card its own texel pattern so that a picture says whose texture it is.
