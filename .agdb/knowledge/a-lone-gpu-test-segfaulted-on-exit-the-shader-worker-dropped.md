---
type: Gotcha
title: "A lone GPU test segfaulted on exit: GPU threads dropped their device as the process ended (debug builds, validation layer)"
description: "Why lone GPU tests crashed after passing in debug builds, why the shader worker and the lit check now join their threads on drop, and how the texture, picture and gallery workers finish"
tags: []
status: stable
generated: { by: codex/gpt-6.3-astra, at: 2026-12-19T05:55:18Z }
touches: ["crates/mg-render/src/game.rs:WorkerLink", "crates/mg-render/src/game.rs:Worker::run", "crates/mg-ui/src/renderer_check.rs:LitCheck", "crates/mg-ui/src/jobs.rs:Retired", "crates/mg-ui/src/model_view.rs:PictureReader", "crates/mg-render/src/renderer.rs:TextureReader"]
asks:
  - "Why does a test binary segfault after the test passes, at exit?"
  - Can Moonglow crash on quit because of a GPU thread?
  - Why do WorkerLink and LitCheck join their threads when dropped?
  - Why did the crash show only with the Vulkan validation layer?
fingerprint: v2-3ce9134a5d0e5f3b
created: 2026-11-22
author: augustaugur
---
What is shown (M5 S1 and its review, 2026-11-22): a crash at process exit in debug builds with Vulkan's validation layer, which wgpu turns on wherever debug assertions are (release builds do not load it). No crash was seen with the layers off (`VK_LOADER_LAYERS_DISABLE='~all~'`). Two cases, each a detached thread holding a `Gpu` clone and still working inside libVkLayer_khronos_validation while main ran libc `exit()` and the layer's destructors:
- `model_view::tests::a_picture_s_water_is_drawn_as_the_area_view_draws_it`, run alone: thread "moonglow shaders" (`mg_render::game::Worker::run`) dropping its device; SIGSEGV 18 runs in 20, 0 in 12 with layers off.
- `drawing::reload_resources_reads_an_area_again_on_a_thread`, run alone: thread "moonglow lit check" (`renderer_check::lit_check`, `probe_lit`) inside `create_render_pipeline`; 9 in 10, 0 in 10 with layers off.

Can Moonglow crash on quit because of a GPU thread? In a debug build with the layer, it could; both of those threads are now joined at drop. `WorkerLink`'s Drop sets a stop flag, drops the job sender and done receiver, and joins (the worker finishes the program it is making, takes no queued job, and leaves the `guard::hold_programs` test loop when told). `LitCheck` keeps its JoinHandle and joins at drop (one `probe_lit` at most, at quit). After: 0 in 20 for each lone test.

Rechecked December 19. Both `TextureReader` and `PictureReader` already stop their queues and join in Drop. The gallery's "moonglow let go" thread used to have a static sender with no join handle. `Thumbnails` now owns one lazy `jobs::Retired` across edits and reloads. Closing the sender drains the queue before joining at shutdown. Dropping every model on the window thread or joining on every resource change would stall a frame. The queue test verifies all 64 drops on one worker before shutdown returns. Both original tests also passed 12 runs each in separate debug processes on Linux with RADV. No crash had been reproduced on the gallery thread itself.

Test: `game::tests::the_shader_worker_has_let_the_gpu_go_when_its_renderer_goes` drops the renderer's shaders on a helper thread and waits 5 s with `recv_timeout`, then checks the waker Arc's count is 1. It needs the 100 ms pause before the drop, or a just-started worker ends within the drop by itself and the test passes with the join removed; with the stop check removed from the hold loop it fails in about 5 s.
