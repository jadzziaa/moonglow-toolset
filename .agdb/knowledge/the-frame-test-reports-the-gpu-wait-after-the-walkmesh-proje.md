---
type: Gotcha
title: The frame test reports the GPU wait after the walkmesh projection
description: "The 3D view can draw while the CPU projects walkmesh triangles, so a shorter overlay step can lengthen the wait reported as gpu."
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-20T03:51:39Z }
touches: ["crates/mg-ui/tests/frame_perf.rs:frames", crates/mg-ui/src/area_view/walk_overlay.rs]
asks:
  - Why does frame_perf report more GPU time after improving the walkmesh overlay?
  - How can I distinguish a regression on the device from a shorter CPU frame?
  - Can I add the median CPU and GPU times in game_shaders_frames_at_144?
fingerprint: v3-4cc793b073aed787.88fc14e2e7abd7e9/486644901ff225c5/b6fc3bf1ad84c43c.b8892af97bda69df
created: 2026-12-20
author: august
---
Read the whole-window and area-only rows separately. The area view submits its render work during the UI pass. Some of that work overlaps the CPU projection and tessellation of the overlay. The whole-window gpu column measures the remaining wait. In six paired runs on the synthetic woods, with game shaders, all selected, the walkmesh shown and no pointer movement, sharing corners cut CPU time by 2.036 ms. The wait rose by 1.880 ms. The device timestamps changed by only 0.016 ms.

For elapsed time add CPU and wait for each frame, then take the median. For the 3D picture, take raw timestamp query results for the same editor and frame. Allow for the first warmup and the last reading after submission. Compare like GPU clocks and save capture pictures separately. See the December 2026 measurements in docs/research/notes_frames.md.
