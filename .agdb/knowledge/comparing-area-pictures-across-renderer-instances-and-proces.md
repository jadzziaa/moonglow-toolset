---
type: Fact
title: Comparing area pictures across renderer instances and processes
description: "How to repeat the campaign draw order check across renderer instances, driver modes and different preceding areas."
tags: []
status: stable
generated: { by: codex/gpt-6.3-astra, at: 2026-12-19T08:44:17Z }
touches: ["crates/mg-render/src/renderer.rs:draw_scene", "crates/mg-render/tests/render.rs:coplanar_meshes_of_one_material_keep_the_scene_s_order"]
asks:
  - Are campaign areas pixel stable between two runs?
  - How did we check draw order outside the 40 areas under nohiz?
  - Why use reversed area order when looking for renderer differences?
fingerprint: v3-f64609d491832950.c17dfc2fe2908d10.f3f41faf54e3c27c
created: 2026-12-19
author: august
---
Repeat a scene and each camera with several independently constructed renderers on the same held GPU. Move on to the next scene without clearing renderer state. Clear textures between modules. Compare the raw RGBA bytes to the first image of the same module, area, camera, day, fog, sky, shader path and sample count. Also compare a new process with the module and area lists reversed. This tests which surfaces win a tie and catches a light atlas left over from a busier scene.

On December 19, 2026, all 118 areas of Prelude and Chapter 1 agreed. Six renderers per process, four processes per sample count. Two ran under RADV_DEBUG=nohiz and two ran normally, the last in reverse order. Overview and 38 m orbit at 38 degrees and yaw 0.63, 640 by 400. Day and night, fog, sky and game shaders each both ways at 1, 4 and 8 samples. Zero differing pixels across 11,328 settings on the RX 9070 XT. References stayed local. The sky switch has no effect where the stock area has no sky. See docs/deferred.md under settled and the local D115 stable probe.
