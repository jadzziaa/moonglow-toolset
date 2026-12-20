---
type: Decision
title: "Phase 1 of the renderer plan: what was tried, what was shown, and why the rest was dropped"
description: "Nine renderer items were built on render-p1 and timed by a rule fixed beforehand; only the skinned draws' bone slices were shown to gain (frame time, with High's GPU time up beside it, taken by the owner), seven were dropped as unshown and the depth-only framebuffer copy is held."
tags: []
status: stable
generated: { by: codex/gpt-6.3-astra, at: 2026-12-19T20:54:48Z }
touches: [crates/mg-render/src/renderer.rs, crates/mg-render/src/game.rs, crates/mg-area/src/scene.rs]
asks:
  - "Was it tried to keep the lights' choice, the shadow maps' tiles or the bind groups between frames?"
  - "Why were the particles kept out of the ranks, or an area's scene settled by counts, dropped?"
  - "Where is the code of Phase 1's dropped renderer items?"
  - Why is the depth-only framebuffer copy held and not merged?
fingerprint: v3-c95cfed4961005cb.e3c58d263995daff/d2e547bd431abdf5/1bdd90f07003a45a.a7a4b8e3cf60c420/4d660f628a7bd61b/f6a2d4a4e543473a.532126dae646f461/349b799cc2c7681b/7391f6aa51be38fa
created: 2026-11-30
author: augustaugur
---
By the owner's word of 2026-11-30: one item kept, seven dropped, one held. The code, tests and a note for each stay on the branch render-p1 (git show of its notes: reachcache-lets-go, lights-shadow-maps-tiles, fb-groups-kept, renames-numbered, the-framebuffer-copy, replaced-vertices, particles-kept, areascene-settles).

Judged in pairs on one scene, one machine (frame_perf's client_frames_at_144, Fast and High, frame and GPU), by a rule and a revert rule hashed before the first run; the kept item timed again on its own, on the branch it is merged from, by a rule of its own:
- SHOWN and kept: the bones a skinned game draw writes. High's GPU time rose beside the gain, in both timings and in every round of the second, its cause unknown: say it wherever the gain is said. The first rule's floor of 2 % was too coarse to count it; the second rule counted it a loss, over the limit set after the first timing by one step of the median, and its word was back to the owner, who took the item with that cost.
- UNSHOWN, dropped (no gain and no loss by the first rule, whose floor could miss a small step of the GPU's time for these too): lights chosen anew by reach alone (fewer meshes choose, as it was meant to; no time shown), the lights' maps' tiles by caster and light (its tiles also drew a few pixels otherwise and were taken out again, cause not settled), groups and sort room kept, renames numbered by address, replaced vertices bound once, particles kept 10 s, the scene settled by counts.
- HELD. The December 19 trial omitted the color binding and the color target when only soft particles need depth. With no water and 160 fires, the 4× overview gained 0.04 ms at 600 frames, 0.01 ms at 1,000, short of 0.02 ms in the repeat. The 8× overview had 5 of 8 pairs within 5% of the same clock in each series. No pooling. In the separate 2,500-frame trial the change at 4× was -0.010 ms in 8 pairs and the change at 8× was -0.020 ms in 7 pairs. Keep a full copy for the game's water and use hard particles for the no-copy control. A run that only has the game's water at 4× with Shaders on never reaches the candidate.

Watch out for the next timing: the first timing's noise was measured in its first minutes alone (spread it over the whole run); a percent floor can hide a clean step of the GPU's time, so judge the GPU against the runs' own spread; the items after the tiles were measured with the tiles in, a shape nobody would merge; read counters by file name, never from two files' output run together. An item that comes back brings a scene that reaches what it changes and its rule first.
