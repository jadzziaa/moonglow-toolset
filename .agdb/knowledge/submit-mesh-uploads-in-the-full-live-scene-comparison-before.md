---
type: Gotcha
title: Submit mesh uploads in the full live scene comparison before the next test uses the shared GPU
description: Why seemingly unrelated GPU tests can lose their buffers after the live area sweep and how to check for staging allocations.
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-13T15:20:53Z }
touches: ["crates/mg-corpus-tests/tests/live_scenes.rs:shipped_areas_draw_through_live_as_the_area_view", "crates/mg-corpus-tests/tests/area_common/mod.rs:shared_gpu", crates/mg-render/src/pool.rs]
asks:
  - Why does a readback or game zeros buffer become invalid after the full area sweep?
  - Why submit when live_scenes does not render a frame?
  - Do fresh GPU handles have independent queues?
  - How did we check pending uploads in the live scene test?
fingerprint: v2-0a40fab0b7b0c045
created: 2026-12-13
author: august
---
The areas integration tests share a wgpu device and queue through `area_common::shared_gpu` and `Gpu::fresh`. A fresh handle gets its own mesh pool. Creating an area scene writes mesh buffers through `pool.rs`. wgpu schedules these transfers at the next queue submission. The test comparing regular and live scenes builds both sets of instances without drawing. Without a submission in the loop, the next drawing test can inherit a whole install's worth of pending writes.

On 2026-12-13, two full corpus runs with one GPU slot on RADV (RX 6950 XT) lost the context after the live scene test, including a run with the machine held exclusively. Different tests using the shared device then failed with invalid readback or game zeros buffers. The driver message alone does not identify which commands caused the loss.

To check the backlog without submitting a full install in one batch, compare the same first 96 areas in fresh processes. Sample `gpu.device.generate_allocator_report()` at the end of the loop body before dropping that area's scene. The original run had 116,324 staging allocations and 924,820,160 bytes allocated in total. Calling `gpu.submit([])` at the end of each area left 428 staging allocations and 2,728,544 bytes in total. Both runs compared 6,160 objects. A final submit and wait brought both to 524,528 bytes. These are allocator readings, not a hardware memory limit. Preserve the assertions, sweep size and GPU lock.
