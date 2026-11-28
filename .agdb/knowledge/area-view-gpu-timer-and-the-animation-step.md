---
type: Decision
title: Area view GPU timer and the animation step
description: "The area view times each picture with TIMESTAMP_QUERY stamps written inside the picture's own submission (Renderer::frame_stamps), read back without waiting, and steps animations by step*ms/budget (capped 0.2 s) while the smoothed GPU time is over 1/144 s."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-28T20:06:24Z }
touches: [crates/mg-ui/src/gpu_timer.rs, "crates/mg-ui/src/area_view.rs:animation_step", crates/mg-render/src/gpu.rs, "crates/mg-render/src/renderer.rs:frame_stamps"]
asks:
  - How does the area view know how long the GPU takes over its picture?
  - "Why do an area's animations step less often on a slow GPU?"
  - How do I make a test think the GPU is slow?
  - "Why did the GPU timer read the CPU's encoding time?"
fingerprint: v2-4928b95ba127255e
created: 2026-11-28
author: augustaugur
---
mg-render's OPTIONAL_FEATURES gained TIMESTAMP_QUERY. GpuTimer (4 slots): begin(gpu, renderer) polls (PollType::Poll), collects mapped slots and sets renderer.frame_stamps = (query set, first index); draw_scene stamps (an empty compute pass's timestamp_writes, TIMESTAMP_QUERY alone, not INSIDE_ENCODERS) at the start of its own encoder and again just before its submit (Renderer::stamp), then leaves frame_stamps taken. end() resolves at QUERY_RESOLVE_BUFFER_ALIGNMENT offsets, copies, map_async; if frame_stamps is still set nothing was drawn and the slot is not read. First version (superseded, 28 Nov): begin and end submitted stamps in submissions of their own around render_targets; the end stamp then waited for the CPU's encoding, and the timer read encode+GPU (in the area of 5,000 about 1.7-1.9 ms is GPU alone after the fix). EMA 0.2; times outside 0..1000 ms ignored. animation_step = step while within budget, else step*ms/budget, max LONGEST_STEP 0.2, never below step: what a picture shows at a moment is unchanged (clock-driven), only how many are drawn. Tests: AreaView::gpu_ms_given (doc(hidden)) overrides the measured time; pictures_timed() counts reads (gpu_memory.rs an_area_s_animations_step_less_often_...).
