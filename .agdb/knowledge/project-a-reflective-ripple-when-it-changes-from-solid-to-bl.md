---
type: Gotcha
title: Project a reflective ripple when it changes from solid to blended water
description: "A compressed arturo texture can have an opaque alpha mean and a translucent last mip. The fallback learns the pass late, and its bounds must still agree with the other meshes in that pass."
tags: []
status: stable
generated: { by: codex/gpt-6.3-astra, at: 2026-12-19T19:10:29Z }
touches: ["crates/mg-render/src/renderer.rs:draw_scene", "crates/mg-render/tests/render.rs:the_nearer_ripple_stays_in_front_of_a_pool_between_two_instances"]
asks:
  - Why does a pool disappear behind reflective water when instancing is on?
  - Where does the fallback switch an opaque ripple to the blended pass?
  - Which bounds do the two parts of shiny water use for batching?
fingerprint: v3-958c145e1635c5e5.4ef8d39c76d28b1b.546677c7cec579f4
created: 2026-12-19
author: august
---
In Renderer::draw_scene the game can treat reflective water as opaque. Moonglow's own shader takes the opacity from the smallest mip of a compressed ripple. On switching from Opaque to Blend in that fallback, project the box too. Otherwise the batcher tests a world box against projected boxes. Comparing two disjoint depths on one sight line can hide an intervening pool.

Use the same model for both ripples. The small test gives the DDS an opaque mean and puts a red pool between the copies. On Vulkan, batching gave a gray center (73, 73, 73) instead of (94, 68, 68). After projection the images matched byte for byte with either Shaders setting and game water off. Keep an unbatched comparison. Large surfaces that happened to block batching hid the error in an earlier test.
