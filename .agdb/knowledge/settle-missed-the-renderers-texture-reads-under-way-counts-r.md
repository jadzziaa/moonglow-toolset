---
type: Gotcha
title: "settle missed the renderer's texture reads: under_way counts Renderer::still_finishing"
description: "Moonglow::under_way had no term for the 3D renderer's textures read apart and game pipelines made apart, so a UI test's settle could return between a picture's reads and its redraw (Largest textures' re-read, 3 to 10 in 30 runs under load); it now counts Renderer::still_finishing, with take_finished called each frame."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-29T04:00:28Z }
touches: ["crates/mg-ui/src/jobs.rs:under_way", "crates/mg-render/src/renderer.rs:still_finishing", crates/mg-ui/tests/app/gpu_memory.rs, crates/mg-ui/src/lib.rs]
asks:
  - Why did the_largest_textures_option_reads_the_textures_again_smaller fail under load?
  - Does settle wait for textures being read apart?
  - "What counts as the window's work under way for the 3D views?"
  - Why is take_finished called every frame?
fingerprint: v2-3f8f1e6fde1ff42a
created: 2026-11-29
author: augustaugur
---
28 Nov 2026 (batch-def1). gpu_memory::the_largest_textures_option_reads_the_textures_again_smaller failed under load with left 9547760 right 15140164 (always the same: the first wave of textures re-read, not the ones the redrawn picture asks for after them). Moonglow::under_way listed jobs, thumbnails, area reading etc. but not the viewport renderer's TextureReader (asked) or game.pending pipelines; settle returned as soon as a frame ran with no repaint asked, then 3 steps were too few. Fix: Renderer::still_finishing(&self) = reader.asked.len() + game.busy(); under_way returns 'textures being read or programs made for a picture' (last in its list, so earlier reasons such as 'an area being read' still win); lib.rs calls vp.renderer.take_finished() at each frame's start so what arrived is taken even when no view draws (else asked would never empty and settle would hang). A/B under three copies of the app tests beside (MOONGLOW_TEST_OUTPUT each its own): unfixed 3/30 and 1/40 and 7/30 failed, fixed 0/100. develop 943a99c9 with one copy beside: 0/30, so whether it was flaky before is not shown; the merge's slower frames (and the animation step that grows while the GPU is slow) make the window between reads and redraw likelier. Not fixed by adding steps.
