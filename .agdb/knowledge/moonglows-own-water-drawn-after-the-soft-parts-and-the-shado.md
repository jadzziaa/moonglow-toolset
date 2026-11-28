---
type: Decision
title: "Moonglow's own water drawn after the soft parts and the shadows (Draw::after_soft)"
description: "Why the fallback (Shaders off) shiny water is a solid draw ranked after the see-through soft parts and the shadow lay, and why it needed no shadow path of its own."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-28T18:40:25Z }
touches: [crates/mg-render/src/renderer.rs]
asks:
  - why does the water show through a see-through card with Shaders off
  - "where is Moonglow's own water in the draw order"
  - "does Moonglow's water take the sun's shadows"
fingerprint: v2-744532c08de6459c
created: 2026-11-28
author: augustaugur
---
2026-11-28 (def-e). Own water (surface.water drawn by Moonglow's shader: Shaders off, game water off, or unlit) is Pass::Opaque with Draw::after_soft: sorted at rank 4 (the soft parts' rank) with bit 60 set, so after every Fringe draw and before the late (framebuffer copy) draws; hint narrowed to 28 bits for the bit. receives is false for it, so the shadows are laid before it and it takes none: matches the client's deep water (0.002 darkening; client_render shadows_on_see_through). The deferred entry feared a separate shadow path; not needed, since own water is opaque (its floor's shadow can't show through it anyway). past_solid treats it as non-solid so the game's solid draws come before it. Rank bits are full (3 bits, 0..7): don't add a rank, use a bit. Tests: render.rs moonglow_s_own_water_is_hidden_behind_a_soft_card, moonglow_s_own_water_takes_no_shadow; reading_soft_depth's Shaders-off picture before/after in eng-logs/def-e/soft-{before,after}.
