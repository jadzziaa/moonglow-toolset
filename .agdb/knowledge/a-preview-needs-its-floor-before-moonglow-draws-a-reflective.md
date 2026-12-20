---
type: Gotcha
title: A preview needs its floor before Moonglow draws a reflective ripple
description: "How a DDS opacity from the smallest mip changes depth and mesh order in a translucent placement preview with Moonglow's water."
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-20T05:27:17Z }
touches: [crates/mg-render/src/renderer.rs, crates/mg-render/tests/render.rs, crates/mg-corpus-tests/tests/game_shaders.rs]
asks:
  - Why can a ghost show the ground through its fountain even when game water is off?
  - Is skipping the ghost depth pass sufficient for a reflective DDS?
  - "What covers mesh order and a bridge in front of a ghost's rippling water?"
fingerprint: v3-f78fe78cbef6b4c7.8a32bfed1985f2b6/f3a20f45092f2623/ff961d35a46e4fa2.51af0e4fdc8d3ccd/ef483138279ac7e8/50addc48691ed147.eb325688dc5c385a/a88c949ac54b49d5/c313a9b157d5d469
created: 2026-12-20
author: august
---
The DDS header or an environment map can make rippling water look solid before the fragment shader samples the smallest mip. In a ghost it already has Pass::Blend. Changing only the placed mesh's Opaque pass misses it.

For the fallback's uncut gray_water, omit the ghost_solid depth and use after_soft on the water. Only omitting depth worked for the model order floor then water. The reverse order still wrote depth over the floor. Keep the game's own reads_fb handling, plain ghost water, and cutouts independent.

The authored reference combines the red floor over black and the water over black. The fraction of the floor that remains is 1 minus the preview opacity times the smallest mip alpha. Reverse the meshes and add a nearer blue bridge as controls. In the full game checks, name MG_GHOST_FOUNTAIN and load the builder haks to exercise the fountain as well as the stock shrine.
