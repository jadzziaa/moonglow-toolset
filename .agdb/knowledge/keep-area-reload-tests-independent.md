---
type: Gotcha
title: Keep area reload tests independent
description: Why area picture tests take the GPU alone and archive tests put their tag rules on disk.
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-26T14:41:46Z }
touches: ["crates/mg-ui/tests/app/drawing.rs:an_area_read_apart_looks_as_one_read_in_the_frame", "crates/mg-ui/tests/app/drawing.rs:reload_resources_reads_an_area_again_on_a_thread", "crates/mg-ui/tests/app/area_view.rs:project_tags"]
asks:
  - Why can an area read in the background show a black tile in a software Vulkan test?
  - Why can a tag warning change in the middle of a paste test?
  - Why does the texture reader report zero after a reload?
fingerprint: v3-ccd29c47c563e7f0.2afabe145fad2f6f.ae8e8dc780e52fb8.e29e75a5bf0c6a00
created: 2026-12-26
author: august
---
The UI harness shares a GPU device across tests. On software Vulkan, concurrent test windows that reloaded the same scene in separate projects sometimes lost geometry in the second picture. All meshes were present and nothing remained pending. Extra frames and clearing textures did not restore the pixels. Giving each window a device of its own or taking the shared device alone kept the images identical. The underlying cause is unconfirmed. Use `mg_testkit::gpu::alone()` before either picture in these comparisons. Keep the background read and exact pixel assertion.

When a test calls Reload Resources itself, turn off automatic reload in that window. A second look at the same change can drop the texture reader and reset its count while the window still shows the cached textures.

For a scratch archive, write project tag rules beside the archive and reread them. The periodic project check clears rules set only in memory if the file is absent. This check still runs with automatic resource reload off.
