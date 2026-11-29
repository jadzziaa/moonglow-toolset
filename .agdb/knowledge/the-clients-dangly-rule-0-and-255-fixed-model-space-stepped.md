---
type: Fact
title: "The client's dangly rule: 0 and 255 fixed, model space, stepped per frame"
description: "How the NWN:EE client swings danglymesh vertices (read 2026-11-28) and how mg_render::dangly models it"
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-29T01:44:57Z }
touches: [crates/mg-render/src/dangly.rs, "crates/mg-preview/src/compose.rs:swing", crates/mg-corpus-tests/tests/client_render/dangly.rs]
asks:
  - which constraint value is fixed in a danglymesh
  - does walking swing a cape or hair in the client
  - what do period and tightness do to a dangly mesh
  - why does a dangly test strip bend in the middle with both ends still
fingerprint: v2-f45ad8f4495b2722
created: 2026-11-29
author: augustaugur
---
Read in the client (client_render/dangly.rs, three batches, 89.8193.37):
- Constraint 0 AND 255 are fixed. Between them a vertex strays at most displacement x (1 - c/255) m; its spring is stiffer the higher c (stiffness ~ c). The wiki's 'constraint multiplies displacement, 0 fixed' and the old 0.5 m x c/255 were wrong; a 0-to-255 gradient strip swings in the middle with both ends still (the first batch's puzzle).
- tightness is stiffness (t8 twice as fast as t2), period is damping (p2 rings, p8 barely overshoots). Not frequency/damping-ratio as the wiki implies.
- Simulated in the model's space: a strip worn by a walking creature never swings; only the node moving in an animation does. Composed::swing takes no transform; Dangly::update gets Mat4::IDENTITY.
- The client steps its springs once a frame: at 30 fps twice as slow as at 60. Moonglow steps by time, fitted at 60 fps: stiffness 180*t*c/127.5, damping 2.4*period, implicit damping.
- nwnmdlcomp-compiled and ASCII models swing alike.
- Reading technique that worked: patched inc_standard paints fract(world x/z) and v per row; a 'time' probe whose node ramps east at 0.3 m/s tells time since the step (the world clock is too coarse); read rows by painted v near a solid marker patch, not by column clustering (GUI/ground pixels chain columns).
- Cost (quiet hold, 300 idling bodies of parts): +1.8 ms frame (springs +0.38, scene +0.25, upload +1.2), within 6.94. Fixed vertices are not simulated; meshes within SHOWN 0.2 mm are not drawn swung (breathing).
