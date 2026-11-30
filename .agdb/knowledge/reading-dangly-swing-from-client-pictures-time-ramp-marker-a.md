---
type: How-to
title: "Reading dangly swing from client pictures: time ramp, marker-anchored rows"
description: "How client_render/dangly.rs reads vertex offsets and time from client screenshots, how exactly (+-36 ms), and the misreads that came before"
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-30T00:37:41Z }
touches: [crates/mg-corpus-tests/tests/client_render/dangly.rs]
asks:
  - "how do I measure a vertex's motion in the game client's pictures"
  - why did the dangly reader find only one probe
  - how do I know the time since an animation step in a client screenshot
  - "how exact are the times read from the client's dangly strips"
fingerprint: v2-856f49ee322452f2
created: 2026-11-29
author: augustaugur
---
Method (2026-11-28):
- The scratch override's inc_standard paints world fract(x), fract(z) and the mesh's v into each fragment; each probe strip has ROWS painted bands.
- Clustering columns (b1's reader) failed: GUI and ground pixels joined the column groups, so only probe 'a' was read and both ends looked like they moved. Read rows by painted v near each probe's solid marker patch instead (read_picture).
- The world clock in pictures is too coarse: add a 'time' probe whose node ramps east at RAMP 0.3 m/s from the step; its x gives time since the step. The reader's pixel grid is 72 ms at 0.3 m/s (every time +-36 ms at best), so compare shape features (peak lag, overshoot, zero crossings) with tolerances, not values at a time.
- Exclude white when finding the clock pixels.
- Two runs, limited to 30 and 60 fps, differ by about twice; their own frame counts are unread and the client's step isn't known. The constants: per-probe searches on one row of the strips, two of them at their grid's edge, then two constants chosen by hand (the proposal, Moonglow's rule).
- Binary models: compile with batch4::nwnmdlcomp; g against gb: the proposal, 'ASCII or compiled'.
- Rows 3 and 4 of the strips are ground in the pictures (the mask).
- Logs are in eng-logs/dangly beside the worktrees (outside the repo); the three search scripts are kept outside the repository (the proposal, Moonglow's rule).
