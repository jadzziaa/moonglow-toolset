---
type: Fact
title: "Render bundles and draw values written into staging memory: what the largest areas' last options measured (Nov 28 2026)"
description: "The game's solid draws recorded in four render bundles on threads were 0.3-0.5 ms slower in area084, inside the spread in the woods (dropped); the draws' values now go into staging memory in two writes a frame instead of 47-82 (0.05-0.16 ms); filling them on threads is allowed by wgpu 30's types but needs push split (about 1 ms at most, not built)."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-28T21:44:26Z }
touches: ["crates/mg-render/src/game.rs:upload", "crates/mg-render/src/game.rs:draw", crates/mg-render/src/renderer.rs]
asks:
  - Would render bundles recorded on threads make area084 or the woods encode faster?
  - "Can the game's draw values be written into staging memory on threads, and does one staging write pay?"
  - "How much of a frame is the game's draws' values, push and upload?"
  - Why was the render bundle prototype dropped?
fingerprint: v2-0788242ebe85e768
created: 2026-11-28
author: augustaugur
---
- Bundles: game.draw made generic over an Encode trait (RenderPass / RenderBundleEncoder; wgpu::util::RenderEncoder wants &'a refs that clash with the pass's lifetime), the solid draws split in 4 parts, each recorded on a scoped thread (GameShaders needed its worker's Receiver in a Mutex to be Sync), executed with execute_bundles, Bound3 reset after. Pictures identical. area084 Shaders on, render_area MG_TIME_RENDER=120, 3 alternated pairs: 8.86/8.66/8.62 bundled against 8.41/5.97/8.17 ms. Woods (frame_perf): overview on 18.64/16.86 against 20.87/16.19, inside the spread; area092 +0.1 to +0.35. wgpu 30 still validates and replays each bundle's commands to HAL on the encoding thread at finish, and each bundle binds its state again. The woods' cost is see-through draws (back to front, interleaved with Moonglow's), which bundles of solid draws don't touch.
- Staging writes: wgpu-core 30's write_buffer makes a staging buffer per call (StagingBuffer::new, a HAL buffer created and mapped). GameShaders::upload made one per region of values and per frame block written: 47 a frame in area084, 82 in the woods. Now the regions go straight into one write_buffer_with view and the frame blocks in one write from the first written to the last (between them the mirror equals the buffer). Alternate frames in one render_area run (Shaders on, 2 runs each, medians of 100): area084 409-571 us against 462-686, woods 664-1,140 against 775-1,302, so 0.05-0.12 and 0.11-0.16 ms. Pictures identical.
- Threads: QueueWriteBufferView is Send + Sync, and WriteOnly<[u8]>::into_chunks::<N>() yields WriteOnly<[u8; N]>, which is Send (only unsized slices aren't), so the types allow it. What blocks it is push: it decides places, material templates and shared lights' places in turn. Measured share: push (writing each draw's values) 1.43-1.50 ms and upload (write_buffer of ~2.7 MB, order, lights) 0.52-0.84 ms, of 8.75 (area084) and 18.7 (woods whole) ms encoded with the Shaders on. Doing push's fill on threads needs push split into placing (sequential) and filling (deferred, its DrawValues borrowed per draw): at most about 1 ms.
- Prototype code was not kept (game.rs reverted); its shape is above.
