---
type: Gotcha
title: "Paper D: mirror pairs, a specular map needs a render hint, an MTR uniform's white initializer"
description: "How item 6's paper D compares two MTRs inside one client picture (mirror pairs), and the three traps met designing it: a spec map without a render hint is never sampled, Roughness alone barely shows, and an unset uniform reads 0 unless initialized."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-12T16:54:43Z }
touches: [crates/mg-corpus-tests/tests/client_render/item6d.rs]
asks:
  - "how do I compare two cards' materials in one client picture?"
  - does fslit read a specular map (texture2) without a render hint?
  - "what does a custom shader's uniform read when the MTR does not set it?"
  - why did Roughness 0.9 alone draw no difference?
fingerprint: v2-6490bf14a19713a2
created: 2026-12-12
author: August
---
Paper D (client_render/item6d.rs) asks whether the client takes an MTR's parameter lines. What designing it settled:

- Two cards at different places can't be compared pixel for pixel (other screen shapes, other point-light lighting). Mirror pairs can: the pair side by side, mirrored about the camera's middle line (camera facing 90, the light on that line), the east card's texture coordinates mirrored (quad_node_uv, MIRRORED); a pixel is read against column 1023 - x. In Moonglow equal MTRs give 0 px apart on every pair (the 'equal' picture), so the method is exact there.
- The stock fslit and fslit_sm define SPECULAR_MAP 0: without a render hint (which picks the _nm programs) texture2 is never sampled, in the client by its source and in Moonglow (Renderer::slots clears the maps). A spec-map control needs the hint on both cards (S1/S0).
- With no Specularity parameter the specularity is the generated 0.04, and Roughness 0.9 against the default 0.55 moved no pixel 12 levels (0 px); Roughness 0.1 alone moves 7,208 of 10,142.
- A uniform with no initializer reads 0 until set (OpenGL). One declared with a value (`uniform vec4 MgTint = vec4(1.0, ...)`) keeps it in the client only while no MTR sets it on that program: U0 drew black in the client because U1, on the same program, set MgTint. Settled by item6q (paper D Q2, start 2): lone programs read the initializer, shared ones 0. Moonglow drew U0 white then; it now follows the client's rule (GameShaders::note_set).
- item6.rs's pieces are shared: layout_of, script_of, run_views, quad_node_uv.
