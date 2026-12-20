---
type: Decision
title: Growing grass during an Area Properties drag
description: "Why the tangent shortcut, batched variants and dropped chunk requests are tied to the tuft layout and the normal frame budget."
tags: []
status: stable
generated: { by: codex/gpt-6.3-astra, at: 2026-12-19T07:56:11Z }
touches: ["crates/mg-area/src/scene.rs:grow_tiles", "crates/mg-area/src/grass_view.rs:tuft_tangents", "crates/mg-ui/tests/frame_perf.rs:grass_frames_at_144"]
asks:
  - Why does moving a grass slider take more than a frame?
  - Why mark the grass tangents as generated?
  - Which chunk jobs survive a change of density?
  - How do I time grass regrowth and check its pictures?
fingerprint: v3-df6b4726f081f578.0bb07b9a2996e30f.02e41a1b947c2827.6b318112286ee01f
created: 2026-12-19
author: august
---
A density edit replaces the grass for every tile, including the cached variants. The walkmesh only needs one read per model. Queue one job per distinct model and variant. Each job has its own seed. Up to three helpers and the caller fill the slots in parallel. The tile order still sets draw order.

A tuft has four vertices and one tangent along its foot. Its back faces need the same tangent. Splitting handedness in the general uploader duplicated the vertices and recalculated the same result. Supply the tangents before uploading but keep tangents_made true so both shader paths keep their behavior. Check both_sides_of_each_tuft_take_the_same_tangents before changing the card or its UVs. A queued chunk holds a weak generation. A reset or a closed view retires pending jobs without waiting behind obsolete GPU uploads.

On the workbench on December 19, 2026, under the exclusive quiet lock, four alternating runs of grass_frames_at_144 with FRAME_VIEW=only_the_drag, FRAME_COUNT=12 measured 22.77 to 24.60 ms before and 3.03 to 3.37 ms after. The view now takes the usual budget. Compare FRAME_SHOTS pictures with both shader settings, leaving out the changing log.
