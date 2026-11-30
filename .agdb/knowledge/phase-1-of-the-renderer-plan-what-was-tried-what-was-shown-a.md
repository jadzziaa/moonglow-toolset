---
type: Decision
title: "Phase 1 of the renderer plan: what was tried, what was shown, and why the rest was dropped"
description: "Nine renderer items were built on render-p1 and timed by a rule fixed beforehand; only the skinned draws' bone slices were shown to gain (frame time, with High's GPU time up beside it, taken by the owner), seven were dropped as unshown and the depth-only framebuffer copy is held."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-30T06:57:58Z }
touches: [crates/mg-render/src/renderer.rs, crates/mg-render/src/game.rs, crates/mg-area/src/scene.rs]
asks:
  - "Was it tried to keep the lights' choice, the shadow maps' tiles or the bind groups between frames?"
  - "Why were the particles kept out of the ranks, or an area's scene settled by counts, dropped?"
  - "Where is the code of Phase 1's dropped renderer items?"
  - Why is the depth-only framebuffer copy held and not merged?
fingerprint: v2-30f832db762cb5fe
created: 2026-11-30
author: augustaugur
---
By the owner's word of 2026-11-30: one item kept, seven dropped, one held. The code, tests and a note for each stay on the branch render-p1 (git show of its notes: reachcache-lets-go, lights-shadow-maps-tiles, fb-groups-kept, renames-numbered, the-framebuffer-copy, replaced-vertices, particles-kept, areascene-settles).

Judged in pairs on one scene, one machine (frame_perf's client_frames_at_144, Fast and High, frame and GPU), by a rule and a revert rule hashed before the first run; the kept item timed again on its own, on the branch it is merged from, by a rule of its own:
- SHOWN and kept: the bones a skinned game draw writes. High's GPU time rose beside the gain, in both timings and in every round of the second, its cause unknown: say it wherever the gain is said. The first rule's floor of 2 % was too coarse to count it; the second rule counted it a loss, over the limit set after the first timing by one step of the median, and its word was back to the owner, who took the item with that cost.
- UNSHOWN, dropped (no gain and no loss by the first rule, whose floor could miss a small step of the GPU's time for these too): lights chosen anew by reach alone (fewer meshes choose, as it was meant to; no time shown), the lights' maps' tiles by caster and light (its tiles also drew a few pixels otherwise and were taken out again, cause not settled), groups and sort room kept, renames numbered by address, replaced vertices bound once, particles kept 10 s, the scene settled by counts.
- HELD, not timed: the framebuffer copy filling the depth alone. Its water scene stops at an assertion (a dragged selection's camera rests) at 288 frames, with and without it; cause unknown, the rule did not foresee it.

Watch out for the next timing: the first timing's noise was measured in its first minutes alone (spread it over the whole run); a percent floor can hide a clean step of the GPU's time, so judge the GPU against the runs' own spread; the items after the tiles were measured with the tiles in, a shape nobody would merge; read counters by file name, never from two files' output run together. An item that comes back brings a scene that reaches what it changes and its rule first.
