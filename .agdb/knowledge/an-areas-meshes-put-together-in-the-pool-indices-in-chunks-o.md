---
type: Decision
title: "An area's meshes put together in the pool; indices in chunks of their own (Nov 28 2026)"
description: "Why the game's solid draws of the first area made bound chunks 1,768 times a frame (the pool's small first chunks, not first-fit alone), how MeshesTogether and the per-kind cursor fixed it (3 binds), what it costs in memory, and why the separate index chunks were measured at only 0.0-0.35 ms."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-28T21:44:13Z }
touches: [crates/mg-render/src/pool.rs, "crates/mg-area/src/scene.rs:update_with", "crates/mg-ui/tests/render_views/mod.rs:scenes_in_turn", "crates/mg-render/src/renderer.rs:BoundMesh"]
asks:
  - "Why did the first area made bind chunks' buffers thousands of times a frame?"
  - "What does Gpu::meshes_together do and who should hold it?"
  - Does sharing one index buffer across chunks make the woods faster?
  - "How do I see how often the game's solid draws change chunk?"
fingerprint: v2-f6b7217e1e61303b
created: 2026-11-28
author: augustaugur
---
- Cause of R9's 1,768 (first scene) / 148 / 3 at 6f5dedd8 with the indices apart (2,106 / 237 / 3 was 26 Nov's build): the pool's ladder of chunk sizes (16k, 16k, 32k ... 512k vertices). The first area put in a fresh device spread across 5 small rigid chunks (MG_POOL_DEBUG=1: 16,384, 16,384, 32,768, 65,536, 131,072 vertices), and game::sort keeps a material's draws in first-draw order, so each material walked all of them. A cursor alone (a mesh goes where the last went) changed nothing measurable (1,766 / 144 / 3): first-fit back-and-forth was not the cause.
- Fix: `Gpu::meshes_together((vertices, indices))` (pool::MeshesTogether guard), held in AreaScene::update_with with AreaScene::unbuilt_extent (mg_render::rigid_extent of the tile and border models not in tile_cache, and on a first build each distinct object look's base model): while held, rigid meshes take only free ranges big enough for all the lot has left (capped at the largest chunk), a chunk made is next_power_of_two(left * 5/4) (at least the first size, at most 512k vertices / 8M indices), and the cursor (Shelf::last) is reset at the start. The room must be the whole lot: with MAX/8, R9's second scene began in the room the first left and overflowed into its own chunk (144 binds). The R9 view "scenes made in turn" (FRAME_VIEW=scenes) now prints 3 / 3 / 3 chunks' buffers bound and 3 / 3 / 3 index chunks (Drawn::index_chunks). A "made second is 0.2-0.4 ms slower" pattern seen in some runs did not hold at the tip (-0.09/-0.13/+0.01 ms).
- Memory: the pool is the Gpu's (one per window: all area tabs, galleries, previews share it; chunks die with their last mesh). The first version gave every lot the largest chunk (38 + 16 MiB): one small tab 57.1 MiB of chunks for 3.5 used. Sized to the estimate: 1/4/8 tabs 5.8/44.2/61.9 MiB (base 7.7/54.0/77.0), area092 10.1 (base 15.4), woods 350.4 (368.0); frame_perf memory_with_tabs_open with FRAME_MEMORY=1 measures it.
- Indices now lie in IndexChunk shelves apart from vertex chunks (MAX_INDICES 8M); BoundMesh binds indices by index chunk. Measured in render_area on alternate frames (old: index buffer bound again at each vertex-chunk change): woods seen whole 0.0-0.25 ms, turned 0.08-0.35, area084 -0.2 to +0.07: the entry's "about 1 ms" estimate was high; the see-through draws' cost is the vertex binds and draws.
- Drawn::chunks now counts vertex-chunk changes (a chunk field, reset per pass); Drawn::solid_chunks the game's solid draws' share (all three call sites, received ones included). In the woods made after the window's scene, solid draws change chunk only ~20 times: the woods' 12,000-17,000 chunk changes are the see-through draws, back to front.
- Pictures byte-identical (frame_perf FRAME_PARTS_SHOTS woods 9 views, render_area area084/area092/woods on/off): Moonglow's own see-through state includes the chunk (renderer.rs, pipeline < 4), and the batcher only reorders draws that don't meet.
