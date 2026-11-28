---
type: Fact
title: "A light's shadow darkness: the fall along the ground, read from the client's shadow plane"
description: "How dark the client draws a lamp's creature shadow (ShadowOpacity x (sqrt(r^2-h^2)-d)/r, independent of area light and lamp color), how it was read (fs_shadowplane patched to paint its vertex alpha), and how Moonglow implements it at Fast and High."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-28T08:52:59Z }
touches: [crates/mg-render/src/shadow.rs, "crates/mg-render/src/scene.rs:light_shadow_fall", "crates/mg-corpus-tests/tests/client_render/batch6.rs:batch6_lamp_shadow_levels"]
asks:
  - "Why is a lamp's shadow too dark or too light in a bright or dark area compared with the client?"
  - "How does the client decide how dark a light's (lamp's) creature shadow is?"
  - "How can I read what alpha the game's shadow plane lays without reading the binary?"
  - "What does a light node's shadowradius do?"
fingerprint: v2-5cb423b39aa12936
created: 2026-11-28
author: augustaugur
---
## The rule (client 89.8193.37, batch6_lamp_shadow_levels, 2026-11-28)
alpha = ShadowOpacity/100 x clamp((sqrt(r^2 - h^2) - d)/r), then min with the shadow plane's screen fade (fs_shadowplane: min(fFade, a*(1-fog))). r = the light's shadowradius (fx_placeable01: 15), h = height of the lifted source (LightOffsetZ + verticaldisplacement) over the receiver, d = horizontal distance from the light. Independent of area ambient/diffuse, lamp color, light radius, caster. Volumes end at r from the lifted source (projectionSource.w).
Fit: rms 0.024 over 11 cases; the rule runs about 0.02 dark (about 0.3 m in d), not settled by pictures.

## How it was read (cheap, decisive)
Put a patched fs_shadowplane.shd in the scratch override: `gl_FragColor = vec4(VertexColor.a, 0.5, 0.25, 1.0);`. The plane's pixels then show the alpha in red (the picture is linear in it: G reads 128, so alpha = R/256), green/blue mark the plane. Shoot from nearly overhead (SetCameraFacing(90, 25, 10)) so the plane's fade is 1. Unproject each pixel to the ground with the fitted camera (close_camera) to get d. The alpha equals 1 - Best/Off of the unpatched pictures.

## Ruled out
- The lamp's share of the light (Moonglow 2026-11-02 to 11-28): matched only in the 0x303030 room it was fitted in.
- 1 - D/r with D the 3D distance: wrong shape (rms 0.07).

## Moonglow
shadow.rs `Fades` (per casting light: lifted source, shadow radius) in the darken uniform; WGSL `dark_of`; High takes the darkest casting light's where the pixel's light is unknown. Placeable LightColor lights are hardcoded in mg-preview compose.rs (radius 10, lift 3, shadowradius 15): an override of fx_placeable01 changes the client, not Moonglow.
