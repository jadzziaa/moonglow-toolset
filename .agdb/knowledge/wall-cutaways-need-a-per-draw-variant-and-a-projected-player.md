---
type: Gotcha
title: Wall cutaways need a per-draw variant and a projected player
description: How to keep opaque wall openings and picks aligned when two cameras share a renderer or the player stands off-center.
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-23T09:47:11Z }
touches: [crates/mg-render/src/cutaway.rs, "crates/mg-render/src/game.rs:PipelineKey", "crates/mg-render/src/game.rs:AssetSources", "crates/mg-area/src/scene.rs:ray_hit_visible", crates/mg-corpus-tests/tests/cutaway.rs]
asks:
  - Why does an opaque wall stay solid with keyholing enabled?
  - Why is an off-axis opening at the center of the screen?
  - Why does an object that receives shadows disappear in a cutaway?
  - How do I pick a wall behind a cutaway?
fingerprint: v3-7eb1e7ada2f718a1.4acfea9137d0d65b.ea080fc563d87a80/d3651876aec625d8/94f1e281d1f08994.0520500aea15003e/445104c0e2745365/378845cc6658cf2f.8d619f4a318e484a.267721df83ee0c1f
created: 2026-12-23
author: August
---
The stock include measures from the screen center and uses the player's depth relative to the camera. The game programs also compile away discard for an opaque material. Enabling the preamble switch alone therefore leaves an opaque wall intact. Carry both the keyholing and discard choices through the draw cache, shader assembly and pipeline prewarming. A camera can aim elsewhere. Translate fragment coordinates only within the keyhole include, in bottom-up pixel coordinates, so other uses such as framebuffer reads stay where they were.

A shadow receiver can move. A test with an ordinary moving panel receiving shadows opened a hole in it until static placement was marked separately. Use the tile and static placeable flags for the opening. Leave occlusion geometry for shadows in place even where the color pass discards a fragment. The area test keeps the wall casting in its unobstructed control and compares the exposed pixels to that control.

Project the opening once per camera. Test world hits on eligible geometry against the same depth, diameter, minimum height and noisy edge as the image. Filtering only the nearest hit can miss a second wall of the same object. Crossing tests concern visibility only, independently of collision queries.
