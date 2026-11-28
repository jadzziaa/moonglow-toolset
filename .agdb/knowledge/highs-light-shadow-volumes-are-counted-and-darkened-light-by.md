---
type: Decision
title: "High's light shadow volumes are counted and darkened light by light"
description: "Why Moonglow's stencil volumes for lights are grouped per light, what that costs, and what the client does where two lamps' shadows meet."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-28T20:08:07Z }
touches: [crates/mg-render/src/volume.rs, "crates/mg-render/src/shadow.rs:Mask"]
asks:
  - Why are the light shadow volumes counted per light at High?
  - Does the client cast shadows from more than one lamp?
  - What does per-light shadow volume counting cost?
  - Has the per-light darken shader been tested on Metal?
fingerprint: v2-83b50962b184f59e
created: 2026-11-28
author: augustaugur
---
2026-11-28 (batch10_two_lamps): a shadow in two casting lamps' reach takes its OWN lamp's fall in the client (0.58/0.52/0.46 vs own 0.59/0.52/0.46, other 0.65/0.72/0.78). High had counted every light's volumes into one stencil and taken the darkest fall (0.62/0.68/0.70).
Fix: Counted.groups (light, start) + reach (world box); each group: count (stencil cleared), darken with instances light..light+1 (LIGHT_VS passes flat light from instance_index), scissored to the reach's screen rect (volume::on_screen; None = a corner behind the eye, whole screen). The shadows' mask is drawn unresolved (Mask::unresolved) and resolved once after (Mask::resolve): a full-screen MSAA resolve per light was most of the cost.
Cost (light_shadows_cost, MG_VOLUMES=1, 16 casting lights, 3440x1440 4x): counted at once 1.5 ms; per light 4.0; + scissor 3.5; + one resolve 2.5. Remaining: two passes per light (stencil clear/store, color load/store). Merging count+darken into one pass per light needs the copy/volumes pipelines given color targets (write mask empty) - not done.
Run-to-run GPU timings drift: whichever side runs second is slower; time each side first and second.
NOT checked on Metal/CI (instance_index in the darken VS).
Both lamps cast in two_lamps (earlier six-lamp ring: only the one nearest the player); not chased, Moonglow casts each creature from its nearest light (owner's ruling).
