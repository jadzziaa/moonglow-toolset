---
type: Decision
title: The Light theme is Crisp; unstroked bars use the track token
description: Light theme = Crisp (white wells); unstroked bars use the track token
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-12T15:41:00Z }
touches: [crates/mg-uikit/src/tokens.rs, "crates/mg-uikit/src/controls.rs:slider"]
asks:
  - Why is a slider rail or progress bar invisible in the light theme?
  - Which token should an unstroked bar or rail use?
  - "Why is the light title bar #e5e8ec and not Crisp's #eceff2?"
  - "Where do the light theme's colors come from?"
fingerprint: v2-eac3e51f7b3d9005
created: 2026-12-12
author: August
---
The Light theme is the owner's Crisp palette (ruling 'light theme: replace', 2026-12-12): white panel, inset, key-bg and tooltip-bg on a #dfe3e8 base. Because wells now equal the panel, anything drawn as an unstroked inset fill (a slider's rail, the Status Bar's job bar, the Faction Editor's Reactions bars) vanished; those use the token 'track' (dark = inset, light = line #cdd3da). Use track, not inset, for any new unstroked bar or rail. The light title-bar/raised is #e5e8ec, not Crisp's #eceff2, because the_title_bar_is_a_step_above_the_body needs >= 1.2:1 on the panel. switch_off #a9b0b9 and slider_thumb_ring #8d949e stay by the owner's ruling of 2026-11-25 (pinned in wave_looks.rs and controls.rs). The fixture tests/fixtures/tokens.css must match LIGHT (the_tokens_are_the_mockups), and user_theme counts the tokens (90).
