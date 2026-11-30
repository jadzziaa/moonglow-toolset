---
type: Gotcha
title: "The sky and its fade test no depth (compare Always), and the fault needs RADV's HiZ"
description: "Why the skybox and its fade draw with compare Always, how the RADV fault was measured (nohiz as the reference), and why pictures with the game's shaders can't be compared hash for hash between renderers."
tags: [rendering]
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-30T08:04:01Z }
touches: [crates/mg-render/src/renderer.rs, crates/mg-render/src/game.rs]
asks:
  - Why does depth_compare(sky) return Always for the skybox and its fade?
  - How do I get a reference picture when RADV pictures vary from draw to draw?
  - "Why do two renderers of one process draw an area differently with the game's shaders on?"
  - Does compare Always on the sky change a picture?
fingerprint: v2-ef6c294b75119bc4
created: 2026-11-30
author: augustaugur
---
The sky and its fade are the first draws on a cleared depth, so LessEqual always passes; with LessEqual and no write, RADV (9070 XT, Mesa 26.3.1) now and then lets a farther mesh show through a nearer one, at 1, 4 and 8 samples. `RADV_DEBUG=nohiz` ends it, and is the reference to compare with. With Shaders off a picture is exactly reproducible under nohiz, so hashes compare; with the game's shaders some 22 areas vary between renderers of one process, so only a paired in-process measurement with a before/before control can judge, and even its rule (differs in both orders, never in before/before) flags 4 of 888 settings where nothing can differ. Compare the same build with itself across processes BEFORE fixing a reference: a 'single hash' measured in one process was not one. A test can hold only the passes' state, not the picture. A control build that replaces every CompareFunction::Always also changes other pipelines that have it: replace only the sky's.
