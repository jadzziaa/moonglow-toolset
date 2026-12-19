---
type: Gotcha
title: Wheel input can outlast a camera pinned at its zoom limit
description: "Why the water benchmark loses its 25 m camera after a long wheel run, how the clamp masks pending input, and what to wait for before testing a drag."
tags: []
status: stable
generated: { by: codex/gpt-6.3-astra, at: 2026-12-19T00:53:26Z }
verified:
  - { by: agdb/0.3.0, at: 2026-12-19T01:20:26Z }
touches: ["crates/mg-ui/tests/frame_perf.rs:drag_selection", "crates/mg-ui/tests/frame_perf.rs:resting_camera", "crates/mg-ui/src/area_view.rs:Wheel"]
asks:
  - Why does the water drag camera assertion fail at 288 frames but pass at 12?
  - How can the camera still move after two identical orbits in frame_perf?
  - What should the harness check before resetting the zoom after a wheel sweep?
fingerprint: v3-abe9dd381cf980e5.4c3cc3b20d5b5ed2.3b524dc300e784ed.bcfc5eb41604d982
created: 2026-12-19
author: august
---
## Reproduction

On 5.32.0, run the ignored release test game_shaders_frames_at_144 with FRAME_AREA=water under the exclusive quiet lock. FRAME_COUNT=12 passed. At 288 the check before dragging the selection failed with a distance of 21.786705 m after the harness set 25 m. The failure came in the first pass with Shaders off.

## Why equal orbits can mislead

The wheel sweep ends with repeated zoom-in events. At the 1 m near limit, two consecutive orbits were equal while egui still reported 43.6 points of smooth wheel input. Setting 25 m made room to zoom again. On successive steps the residual vertical deltas were 37.1 and 31.6 points. The actual orbit distances became 23.210386 and 21.786705 m.

## Diagnostic control

A scratch copy of the same test linked to the release libraries reproduced the failure. In the same binary, requiring both an unchanged orbit and zero smooth scroll delta before resetting the distance held 25 m across both following steps with Shaders off and on. The whole 288-frame test finished with its original assertion and budget. Both harness paths now use the same bounded wait in resting_camera. The release binary passed at 12 and 288 frames under exclusive quiet with one GPU slot. The product zoom rules are unchanged. The probe establishes the setup cause only. A renderer comparison needs fresh runs of both variants under the original conditions.
