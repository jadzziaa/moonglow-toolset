---
type: Fact
title: Lamp shadow plane is a 9-triangle fan about the light (the 0.02 residual)
description: "Why the client's light shadow ran about 0.02 lighter than the straight-distance rule, and how Moonglow matches it with fan_distance."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-28T20:08:07Z }
touches: ["crates/mg-render/src/scene.rs:fan_distance", crates/mg-render/src/shadow.rs, "crates/mg-corpus-tests/tests/client_render/batch10.rs:batch10_plane_world"]
asks:
  - "Why does the client's lamp shadow run about 0.02 lighter than the rule?"
  - "What shape is the client's shadow plane under a light?"
  - What is fan_distance for?
  - Which lamp shadow case still differs from the client?
fingerprint: v2-26258cd8442273c8
created: 2026-11-28
author: augustaugur
---
Settled 2026-11-28 from batch10_plane_world pictures (plane world x/y painted, no client code read). Over each shadow the client alpha is AFFINE in world (fit rms 0.0011 = 8-bit floor; radial 0.0013-0.0022); gradient |g| = 1/14.2 (= (1/15)/cos20) and its direction snapped toward the middles of 40-degree sectors. So the plane is a fan of 9 triangles about the light (corners at world angles 0, 40, ... deg; not turned by the lamp or the camera), vertex alpha = the rule at the corners, blended. Fit: every pixel of 5 rings to 0.0016-0.0020 (straight rule 0.016-0.019); N=9 phase 0 the best of N 5..16, every degree.
Moonglow: scene::fan_distance (Rust) and fan_distance in the darken WGSL (SHADOW_FAN passed by format!) replace the straight distance in light_shadow_fall/dark_of. Replays: ring a each shadow within 0.003; batch6 levels within 0.01.
Earlier wrong lead: an 'offset source 0.2 m east, radius 14.5' fit (rms 0.006) was this fan seen through a radial model. The dFdx x40 gradient run was too coarse; the affine-vs-radial per-shadow fit on the existing x/y pictures is what showed it.
Still open: with shadowradius 25/30 the commoner 10.5 m SW is darker in the client than the fan (0.56 vs 0.51; fresh_mix 0.19 vs 0.11); needs a plane_world run with sr 25.
