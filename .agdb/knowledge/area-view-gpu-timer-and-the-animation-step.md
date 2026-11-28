---
type: Decision
title: Area view GPU timer and the animation step
description: "The area view times each picture with TIMESTAMP_QUERY stamps in empty compute passes, read back without waiting, and steps animations by step*ms/budget (capped 0.2 s) while the smoothed GPU time is over 1/144 s."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-28T19:24:06Z }
touches: [crates/mg-ui/src/gpu_timer.rs, "crates/mg-ui/src/area_view.rs:animation_step", crates/mg-render/src/gpu.rs]
asks:
  - How does the area view know how long the GPU takes over its picture?
  - "Why do an area's animations step less often on a slow GPU?"
  - How do I make a test think the GPU is slow?
fingerprint: v2-f3de0a80d01b4e9d
created: 2026-11-28
author: augustaugur
---
mg-render's OPTIONAL_FEATURES gained TIMESTAMP_QUERY. GpuTimer (4 slots): begin() polls (PollType::Poll), collects mapped slots, submits a begin stamp; end() submits the end stamp, resolves at QUERY_RESOLVE_BUFFER_ALIGNMENT offsets, copies, map_async. Stamps use an empty compute pass's timestamp_writes (TIMESTAMP_QUERY alone, not INSIDE_ENCODERS). EMA 0.2; times outside 0..1000 ms ignored. animation_step = step while within budget, else step*ms/budget, max LONGEST_STEP 0.2, never below step: what a picture shows at a moment is unchanged (clock-driven), only how many are drawn. Tests: AreaView::gpu_ms_given (doc(hidden)) overrides the measured time; pictures_timed() counts reads (gpu_memory.rs an_area_s_animations_step_less_often_...).
