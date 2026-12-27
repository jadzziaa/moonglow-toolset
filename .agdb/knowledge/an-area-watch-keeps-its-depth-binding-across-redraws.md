---
type: Gotcha
title: An area watch keeps its depth binding across redraws
description: How sample changes affect an inactive area tab and the watch readback still in flight.
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-27T02:53:56Z }
touches: ["crates/mg-ui/src/area_view.rs:Watching::samples_changed", "crates/mg-ui/src/area_view.rs:Watching::after_drawing", "crates/mg-render/src/watch.rs:Sampler::new", "crates/mg-ui/tests/app/gpu_memory.rs:watch_ready_frame"]
asks:
  - Why does wgpu reject binding 0 of watch after switching anti-aliasing?
  - Why can the area look fine but its watch see no colored points?
  - What makes an anti-aliasing test exercise the area watch reliably?
fingerprint: v3-111635b08ec094fd.0384bf812846ffbc.4a5d41901ea83b8c.d9ce9b0666777964.55f5ae91139ca124
created: 2026-12-27
author: August
---
A watch sampler binds the depth texture as single-sampled or multisampled. Releasing targets leaves the sampler on the area view, even when its tab has been behind another or closed. Rebuilding the renderer alone can leave a sampler expecting the opposite binding. The next watch read then fails validation. The application logs GPU errors, so the picture can still look correct.

When the effective sample count changes, clear each area's sampler and the matching pending observation together. Keep the watch history and cadence. A command holding area pictures also holds the old targets, so wait until it releases them before switching the shared renderer.

Tests need to advance the UI clock past the watch interval and require a ready observation timestamped after the change, with both depth and colored points. An earlier read can arrive after the switch. Counting rendered frames alone misses this path.
