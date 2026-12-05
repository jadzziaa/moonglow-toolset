---
type: Decision
title: "Shadows' receivers: one rule and one walk for the sun and the lights"
description: "Which meshes count as shadow receivers for the sun's map and the lights' bins floor, and where that floor is computed."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-05T12:07:16Z }
touches: [crates/mg-render/src/shadow.rs, crates/mg-render/src/renderer.rs]
asks:
  - "Why is LightPlan::floor minus infinity when light_plan returns it?"
  - "Which meshes count as shadow receivers for the floor and the sun's map region?"
  - "Does a ghosted or Fade-hidden low receiver lower the lights' shadow floor?"
  - "Why does receives_on use the bucket's first mesh's alpha?"
fingerprint: v2-a082a2ae60e137d5
created: 2026-12-05
author: augustaugur
---
- One rule, `shadow::receives_on`: an instance with `receives_shadows`, opacity 1 (one drawn see-through is drawn after the shadows are laid, darkened by none), the mesh not hidden by Fade Geometry, and its bucket's first mesh's alpha above 0 (static geometry is drawn with the bucket lead's alpha, so a mesh of own alpha 0 after a solid one of the same texture is drawn and receives). The renderer marks the same meshes `receives` before laying shadows.
- Before review 5.16 RN3 the lights' floor (`receivers_floor`) kept every mesh of every receiving instance, and the sun's plan used the mesh's own alpha. Ghosted or hidden low receivers only lowered the lights' floor, so `bins` cut less: conservative, no picture differed.
- `light_plan` leaves `LightPlan::floor` at minus infinity (nothing cut). `draw_scene` sets it after the sun's plan joins, from that plan's walk (`plan_and_receivers` returns the box when the sun's shadows are on), else from `shadow::receivers`. One walk a frame, on the plan's thread with the sun on.
- Checked: a ghosted receiver 3 m under a lit floor with a lamp's shadow, Fast and High: the pictures are identical byte for byte before and after, while the bins list went from 281 to 263 entries. Cost at 16,000 receiving meshes (release): both plans 0.31-0.45 ms to 0.14 ms with the sun on; the receivers' walk alone 0.17-0.19 ms to 0.10 ms.
