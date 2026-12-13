---
type: Gotcha
title: "Item 6 paper D Q2: an unset uniform's initializer, and a builder's appearance rows moving the camera"
description: "The client keeps a custom program's GLSL uniform initializer only while no MTR sets that uniform on that program (else 0); how item6q read it, why its first start was void (the builder's appearance.2da row 1, the player, HEIGHT 2), and the creature facing catch."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-12T19:15:59Z }
touches: [crates/mg-corpus-tests/tests/client_render/item6q.rs, crates/mg-corpus-tests/tests/client_render/custom_body.rs]
asks:
  - "does the client keep a GLSL uniform initializer when the MTR doesn't set the uniform?"
  - "why was the client's camera closer than SetCameraFacing asked?"
  - "which appearance.2da rows must a client reading with a builder's files keep stock?"
  - why do creatures placed with facing 270 face east?
fingerprint: v2-ac09b2f2e817a8c9
created: 2026-12-12
author: August
---
- item6q (paper D Q2, start 2, 2026-12-12) read each card as a ratio to a reference card set to the initializer. Each role had its own uniform name (lone L, shared S, reference R), so no value could pass between roles by name.
  - Lone programs (no MTR sets the uniform): float 1.013, vec4 1.004, the initializer.
  - Shared programs (a sibling MTR sets 0.8): 0.000, not the sibling's value.
  - Draw order was not read.
  - Moonglow now does the same (the owner's rule A): GameShaders::note_set keeps each custom pair's MTR parameter names from Renderer::slots, and set_by_mtrs turns a declared uniform (Key::ParamOr) in that set into Key::Param. Every mesh's slots of a model new to the renderer are made before the frame's draws, so a one-frame picture doesn't depend on draw order. Registering at draw time failed: SV0 was drawn before SV1 and kept the initializer.
- Start 1 was void.
  - The builder's appearance.2da row 1 is the client's default player (the elf). It set HEIGHT 2 against the game's 1.75 (and HEAD_NAME j_kao).
  - The client's camera follows the player's height, so both views came out closer.
  - Rows 1 and 6 must be the game's own, column by column, not only the race letter. custom_body.rs swaps only the letter, so its camera may have been off in the same way.
- A placed creature's rotation is the facing less 90 degrees. custom_body.rs passes 270 and its bodies face east; item6q passes 180 to face a camera looking north.
- The builder's FFXIV bodies can't tell the initializer from 0: Moonglow's pictures with the unset initializers zeroed are 0 px apart. Each MTR sets the palette row it uses, and illumColor needs a glow mask.
