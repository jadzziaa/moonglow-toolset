---
type: Gotcha
title: Reproduce the walkmesh overlay and compare moving frames
description: "A fixed camera clock alone does not make frame_perf captures repeatable. Move and clip the ground by shared corners, then compare consecutive and alternating runs."
tags: []
status: stable
generated: { by: codex/gpt-6.3-astra, at: 2026-12-19T12:17:42Z }
touches: ["crates/mg-ui/src/area_view/walk_overlay.rs:Overlay", "crates/mg-ui/tests/frame_perf.rs:view_in"]
asks:
  - Why do frame_perf captures differ from the same binary?
  - How do I test the moving ground walkmesh?
  - What do the GPU figures beside the CPU timings mean?
fingerprint: v3-bba176bc10a080c8.0ede308925345c4f.aac2997541e9dd82
created: 2026-12-19
author: august
---
The ground projection used to build three new vertices for every face in every moving frame. Keep one model per distinct walkmesh in the area and index corners by exact position and walkability so a boundary still has both colors. Keep the original clipping fan for a triangle crossing the near plane. Compare every indexed triangle in order against the old projection over a range of camera angles, and keep an old picture alive while the new one is built.

For area084 and the synthetic woods, capture twice from the same executable before comparing builds. Keep the same scratch path. A fixed animation clock still leaves wall clock log entries and effects that started a different number of frames into asynchronous loading. Only the FRAME_SHOTS path normalizes log times, restarts the emitters together and runs a fixed lead-in. In the timed harness the extra GPU wait after encoding can rise when the CPU finishes earlier. Use area_parts timestamps and comparable GPU clocks for a GPU comparison.
