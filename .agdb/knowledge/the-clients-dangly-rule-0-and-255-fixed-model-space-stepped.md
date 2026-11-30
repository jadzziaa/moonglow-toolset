---
type: Fact
title: "The client's dangly rule: 0 and 255 fixed, model space; its own step not known"
description: "How the NWN:EE client swings danglymesh vertices (read 2026-11-28 on test strips alone; corrected 2026-11-29: the client's step rate isn't known, times late by 10 to 35 ms), how mg_render::dangly models it, and which of the toolset's views swing them (previews, not the area view)"
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-30T00:56:45Z }
touches: [crates/mg-render/src/dangly.rs, "crates/mg-preview/src/compose.rs:swing", crates/mg-corpus-tests/tests/client_render/dangly.rs]
asks:
  - which constraint value is fixed in a danglymesh
  - does walking swing a cape or hair in the client
  - what do period and tightness do to a dangly mesh
  - is it known at what rate the client steps its dangly springs
fingerprint: v2-f45ad8f4495b2722
created: 2026-11-29
author: augustaugur
---
Read in the client on test strips of our own (client_render/dangly.rs, three batches, 89.8193.37); no cape, hair, robe or tail was measured (looked at in one run of the game's own creatures, where no swing could be told at that distance):
- Constraint 0 AND 255 are fixed. Between them a vertex strays at most displacement x (1 - c/255) m; its spring is stiffer the higher c (stiffness ~ c). The wiki's 'constraint multiplies displacement, 0 fixed' and the old 0.5 m x c/255 were wrong; a 0-to-255 gradient strip swings in the middle with both ends still (the first batch's puzzle).
- tightness is stiffness (t8 against a: a ratio of two searched optima on one row, 2.05 at 30 and 2.03 at 60), period is damping (p2 rings, p8 barely overshoots). Not frequency/damping-ratio as the wiki implies.
- Simulated in the model's space: by walking none could be told: in none of 150 pictures (131 clocks) could a swing be told, and one of up to 0.041 m could hide. One strip worn as an effect's root, one walking speed, 30 frames a second, one stop and one turn (which falls between two pictures). That a creature's own dangly parts don't swing by walking is inferred. (The strip was up to 0.078 m from its marker in the table, the whole strip read apart from it alike at all rows (cause inferred: the reader's).) Moonglow swings a mesh by its node moving in an animation alone. Composed::swing takes no transform; Dangly::update gets Mat4::IDENTITY.
- Its own step isn't known. The PICTURES changed about 15 times a second under the limiter at 30 and about 31 at 60 (inferred: clock steps of 65, 97, 162 and 227 ms, 2, 3, 5 and 7 times 32.4); whether the springs stepped so isn't known and a factor of about two hangs on it. What was read: searched rates 1.6 to 2.0 times lower in a run limited to 30 than in one at 60, whose own frame counts are unread. In the run limited to 30 the strip swung slower by the clock than in the one at 60 (probe `a`, row 5: first crossing about 212 against 134 ms, second about 565 to 644 against 278 to 356, each ±36 ms, and late as below; the searched rates' ratio is 1.95). RUN, tables, one run each (recomputed by the pipeline). That the game's swing depends on its frame rate, and not on the time passed, is inferred. Moonglow steps by the time passed (in steps of at most 1/120 s), at a speed chosen against the client's strips under its frame limiter at 60: stiffness 180*t*c/127.5, damping 2.4*period, implicit damping; from per-probe searches on one row of the strips, two of them at their grid's edge, then two constants chosen by hand (180 and 2.4: no calculation kept). Lateness: the reader's pixel is 72 ms (+-36) and its times read late by about 10 to 35 ms in the runs limited to 30; at 60 the lateness isn't known (-6 to +56). The wide search, rms, whether the limits under-swing (limits30, 127: 0.208 seen west, 0.157 east, Moonglow's update 0.169 at 60 updates a second; not settled): the proposal, 'Moonglow's rule', which says whose each figure is.
- nwnmdlcomp-compiled and ASCII: g against gb at 30 only, rows 0-2 and 5-10, median 0.008, largest 0.0275 m (recomputed by the pipeline); ab and a not compared.
- Reading technique that worked: patched inc_standard paints fract(world x/z) and v per row; a 'time' probe whose node ramps east at 0.3 m/s tells time since the step (the world clock is too coarse); read rows by painted v near a solid marker patch, not by column clustering (GUI/ground pixels chain columns).
- Cost (quiet hold, 300 idling bodies of parts): +1.8 ms frame (springs +0.38, scene +0.25, upload +1.2), within 6.94. Fixed vertices are not simulated; meshes within SHOWN 0.2 mm are not drawn swung (breathing).

- Where it swings in the toolset: the model and blueprint previews (model_view, while they play), not the area view, which draws with scene_hiding, without mg_area::Live (owner's ruling 2026-11-29: no for now, until the game is read swinging a garment).
