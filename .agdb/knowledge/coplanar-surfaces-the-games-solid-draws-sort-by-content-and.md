---
type: Gotcha
title: "Coplanar surfaces: the game's solid draws sort by content, and what a renderer still keeps from before"
description: "Why pictures differed from renderer to renderer with the game's shaders, what the content sort fixed, and why a renderer that drew an area of many lights still draws others' light shadows coarser"
tags: [rendering]
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-30T19:46:10Z }
touches: [crates/mg-render/src/game.rs, "crates/mg-render/src/shadow.rs:hold"]
asks:
  - why do two renderers of one scene draw different pixels where two surfaces lie in one place
  - "what order are the game's solid draws sorted in"
  - why does a picture differ after another area or module was drawn first
  - why are light shadows coarser after a big area
fingerprint: v2-e601348feb9154c1
created: 2026-11-30
author: augustaugur
---
The game's solid draws were sorted by pipeline id and the material's place, numbers given as things are made, so coplanar surfaces' winner differed between renderers. They are sorted by a hash of the pipeline key's line, a hash of the material's names and values (our own FNV-like hash with pinned values: std's hash and addresses differ between builds and processes), then the mesh's first draw in the frame. The winner is not chosen to agree with the client.

Judged (2026-11-30, RX 9070 XT, RADV_DEBUG=nohiz, 1,848 settings, 40 areas): nothing varies within a renderer's fresh state any more (430 did). The rule as first written also asked that a renderer that drew another module first draw as a fresh one: that FAILED in 39 settings, and the clause was changed after those figures. Cause of the 39, by a probe with the atlas laid out exactly: LightMaps::hold grows the lights' shadow atlas and never shrinks it (4x512, 8x512, past 64 maps 16x256). Mended 2026-12-12: the atlas is laid out afresh in a frame whose tiles are all drawn anew (see the note on the lights' shadow atlas).

When comparing renderers' pictures: keep the machine to itself; addresses are no use as keys between processes. One window that opened the Prelude, then Chapter 1's map_m1q4b in the top-down view, drew what a fresh window did even with the old order (12 windows, one picture): not shown there, which says nothing of other areas or cameras.
