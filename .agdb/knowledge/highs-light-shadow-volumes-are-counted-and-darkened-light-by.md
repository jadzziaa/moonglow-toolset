---
type: Decision
title: "High's light shadow volumes are counted light by light, laid as the darkest"
description: "Why Moonglow's stencil volumes for lights are grouped per light, why their darkening goes through a MIN-blended lights' mask laid once, what that costs, and what the client does where two lamps' shadows meet."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-28T23:12:22Z }
touches: [crates/mg-render/src/volume.rs, "crates/mg-render/src/shadow.rs:Mask"]
asks:
  - Why are the light shadow volumes counted per light at High?
  - "Where one creature's shadows from two lamps overlap, which does the client draw?"
  - "What is the lights' mask in volume.rs and why a MIN blend?"
  - Has the per-light darken shader been tested on Metal?
fingerprint: v2-d1a898eb26faebff
created: 2026-11-28
author: augustaugur
---
2026-11-28 (batch10_two_lamps): a shadow in two casting lamps' reach takes its OWN lamp's fall in the client (0.58/0.52/0.46 vs own 0.59/0.52/0.46, other 0.65/0.72/0.78). High had counted every light's volumes into one stencil and taken the darkest fall (0.62/0.68/0.70).
Fix: Counted.groups (light, start) + reach (world box); each group: count (stencil cleared), darken with instances light..light+1 (LIGHT_VS passes flat light from instance_index), scissored to the reach's screen rect (volume::on_screen; None = a corner behind the eye, whole screen). The shadows' mask is drawn unresolved (Mask::unresolved) and resolved once after (Mask::resolve): a full-screen MSAA resolve per light was most of the cost.

2026-11-28 later (batch10_casting_lights `overlap`: two lamps 1 m apart, one commoner): where ONE object's shadows from two lamps lie over each other, the client lays the DARKER (alpha - darker fall -0.003; - the two laid over each other -0.229). Per-light darkening with alpha blending laid both (High +0.221 too dark); Fast's maps already took the darker.
Fix: the lights' darken pipeline writes 1 - a into a per-view "lights' mask" (R8Unorm, the view's samples, made with the stencil texture: StencilTarget's 4th view), blend Min, cleared WHITE by the first light group (`first_light` taken per group in `lay`). After the groups, Pipelines::apply draws once full-screen (textureLoad per sample, discard m >= 1) with a MULTIPLY blend (Zero/Src) into the picture and the shadows' mask's unresolved view. Overlap then 0.0000 against the client. Render test two_lamps_shadows_over_each_other_take_the_darker.

Cost (light_shadows_cost, MG_VOLUMES=1, 16 casting lights, 3440x1440 4x): counted at once 1.5 ms; per light 4.0; + scissor 3.5; + one resolve 2.5. Remaining: two passes per light (stencil clear/store, color load/store). Merging count+darken into one pass per light needs the copy/volumes pipelines given color targets (write mask empty) - not done.
Run-to-run GPU timings drift: whichever side runs second is slower; time each side first and second.
NOT checked on Metal/CI (instance_index in the darken VS; the apply pass's multisampled textureLoad with sample_index).
