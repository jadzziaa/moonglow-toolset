---
type: Fact
title: Dangly meshes advance on both frames of a pair with one world clock
description: "How to count the client’s frames and read its strip probes, and which vertices and views swing."
tags: []
status: stable
generated: { by: codex/gpt-6.3-astra, at: 2026-12-19T09:30:23Z }
touches: [crates/mg-render/src/dangly.rs, "crates/mg-preview/src/compose.rs:swing", crates/mg-corpus-tests/tests/client_render/dangly.rs]
asks:
  - How often does a dangly mesh step under the client limiter?
  - Why does the world clock undercount frames?
  - Which constraint fixes a danglymesh vertex?
  - How does a vertex rebound at the reach?
fingerprint: v3-0efe1c7e86cd5539.b7f9b9e8278c2286/61fe9c123ddb66f0/108200b1e3948b8c.e611bb2518a3b192.b32426aee2ba824a/8b024f358ab0f37b/db2eb6519beffc3e
created: 2026-11-29
author: augustaugur
---
Read in the client on test strips of our own (client_render/dangly.rs, three batches, 89.8193.37); no cape, hair, robe or tail was measured (looked at in one run of the game's own creatures, where no swing could be told at that distance):
- Constraint 0 AND 255 are fixed. Between them a vertex strays at most displacement x (1 - c/255) m; its spring is stiffer the higher c (stiffness ~ c). The wiki's 'constraint multiplies displacement, 0 fixed' and the old 0.5 m x c/255 were wrong; a 0-to-255 gradient strip swings in the middle with both ends still (the first batch's puzzle).
- tightness is stiffness (t8 against a: a ratio of two searched optima on one row, 2.05 at 30 and 2.03 at 60), period is damping (p2 rings, p8 barely overshoots). Not frequency/damping-ratio as the wiki implies.
- Simulated in the model's space: by walking none could be told: in none of 150 pictures (131 clocks) could a swing be told, and one of up to 0.041 m could hide. One strip worn as an effect's root, one walking speed, 30 frames a second, one stop and one turn (which falls between two pictures). That a creature's own dangly parts don't swing by walking is inferred. (The strip was up to 0.078 m from its marker in the table, the whole strip read apart from it alike at all rows (cause inferred: the reader's).) Moonglow swings a mesh by its node moving in an animation alone. Composed::swing takes no transform; Dangly::update gets Mat4::IDENTITY.
- The clock can advance by 31 ms and then zero under the client's limiter at 60. The strip still moves in both presents. Measure each with XDamage and Present and subtract (u - 0.5) times the strip width to read the center even with half a row hidden. Steady 60 Hz and pairs under the limiter at 60 give different swings at constraint 127.
- December 19, 2026. A positive frame takes 12.8 to 34.7 ms in the fit. Use semi-implicit Euler, stiffness 64 times tightness times c / 127.5 and damping 1.5 times period. Keep the velocity at the reach. The previous 180 and 2.4 followed from counting too few pictures. See the 12 replays in docs/animated-objects-proposal.md, including four held back from the fit.
- nwnmdlcomp-compiled and ASCII: g against gb at 30 only, rows 0-2 and 5-10, median 0.008, largest 0.0275 m (recomputed by the pipeline); ab and a not compared.
- Reading technique that worked: patched inc_standard paints fract(world x/z) and v per row; a 'time' probe whose node ramps east at 0.3 m/s tells time since the step (the world clock is too coarse); read rows by painted v near a solid marker patch, not by column clustering (GUI/ground pixels chain columns).
- Cost (quiet hold, 300 idling bodies of parts): +1.8 ms frame (springs +0.38, scene +0.25, upload +1.2), within 6.94. Fixed vertices are not simulated; meshes within SHOWN 0.2 mm are not drawn swung (breathing).

- Where it swings in the toolset: the model and blueprint previews (model_view, while they play), not the area view, which draws with scene_hiding, without mg_area::Live (owner's ruling 2026-11-29: no for now, until the game is read swinging a garment).
