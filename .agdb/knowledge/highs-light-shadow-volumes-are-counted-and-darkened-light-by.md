---
type: Decision
title: "High's light shadow volumes are counted and darkened light by light"
description: "Why Moonglow's stencil volumes for lights are grouped per light, and what the client does where two lamps' shadows meet."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-28T19:21:47Z }
touches: [crates/mg-render/src/volume.rs, crates/mg-render/src/shadow.rs]
asks:
  - Why are the light shadow volumes counted per light at High?
  - Does the client cast shadows from more than one lamp?
  - What does a shadow look like where two lamps reach it?
  - Has the per-light darken shader been tested on Metal?
fingerprint: v2-f303b0fae196d9d7
created: 2026-11-28
author: augustaugur
---
2026-11-28 (batch10_two_lamps): a shadow in two casting lamps' reach takes its OWN lamp's fall in the client (0.58/0.52/0.45 vs own 0.59/0.52/0.46, other 0.65/0.72/0.79). High had counted every light's volumes into one stencil and taken the darkest fall (0.62/0.68/0.70).
Fix: Counted.groups (light, start); each group: clear stencil, count, darken with a draw of instances light..light+1; LIGHT_VS passes flat light (instance_index) to fs, a = dark_of(light, ...). OVERFLOW = MAX_FADE_LIGHTS.
- Overlap of two lights' shadows: High lays each over the other (as two plane passes); Fast takes the darker.
- NOT checked on Metal/CI: the darken shader uses instance_index.
- Contradiction recorded: in two_lamps BOTH lamps cast (earlier six-lamp ring: only the one nearest the player). When the client casts from more than one was not chased; Moonglow casts each creature from its nearest light by the owner's ruling.
