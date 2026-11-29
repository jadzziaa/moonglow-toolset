---
type: How-to
title: "Reading dangly swing from client pictures: time ramp, marker-anchored rows"
description: "How client_render/dangly.rs reads vertex offsets and time from client screenshots, and the misreads that came before"
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-29T01:46:25Z }
touches: [crates/mg-corpus-tests/tests/client_render/dangly.rs]
asks:
  - "how do I measure a vertex's motion in the game client's pictures"
  - why did the dangly reader find only one probe
  - how do I know the time since an animation step in a client screenshot
  - "why does the client's dangly swing depend on the frame rate"
fingerprint: v2-856f49ee322452f2
created: 2026-11-29
author: augustaugur
---
Method (2026-11-28):
- The scratch override's inc_standard paints world fract(x), fract(z) and the mesh's v into each fragment; each probe strip has ROWS painted bands.
- Clustering columns (b1's reader) failed: GUI and ground pixels joined the column groups, so only probe 'a' was read and both ends looked like they moved. Read rows by painted v near each probe's solid marker patch instead (read_picture).
- The world clock in pictures is too coarse: add a 'time' probe whose node ramps east at RAMP 0.3 m/s from the step; its x gives time since the step. The client moves animated nodes in steps of about 66 ms, so compare shape features (peak lag, overshoot, zero crossings) with tolerances, not values at a time.
- Exclude white when finding the clock pixels.
- The client steps dangly springs per frame: runs at 30 and 60 fps differ by twice; fit at 60.
- Binary models: compile with batch4::nwnmdlcomp; they swing as ASCII does.
- Logs and fit scripts are in eng-logs/dangly beside the worktrees (outside the repo).
