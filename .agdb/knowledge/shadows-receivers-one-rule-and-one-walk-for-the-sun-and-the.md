---
type: Decision
title: "Shadows' receivers: one walk for the sun and the lights, the alpha term apart"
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
- Shared part, `shadow::receives_whole`: an instance with `receives_shadows`, opacity 1 (one drawn see-through is drawn after the shadows are laid, darkened by none), the mesh not hidden by Fade Geometry.
- The lights' floor (`receives_on`) adds the alpha the mesh is drawn with: its bucket's first mesh's (static geometry is drawn with the bucket lead's alpha, so a mesh of alpha 0 of its own after a solid one of the same texture is drawn and receives). The sun's map region keeps the mesh's own alpha, as before.
- Why the alpha term differs: with the bucket rule for the sun too (branch `ar516-q-rn3-bucket-rule`), a bucketed mesh of own alpha 0 joins the sun's map region, the texels change size, and 65 pixels of a sun shadow's edge differ at Fast. That is an owner question (review 5.16 RN3), so the sun's rule was left as it was.
- This is not exactly the renderer's `receives`: blended (`ordered`) and water meshes are in the boxes but not marked `receives`, and grass is marked but in neither box. Both are conservative or old.
- `light_plan` leaves `LightPlan::floor` at minus infinity (nothing cut). `draw_scene` sets it after the sun's plan joins, from that plan's walk (`plan_and_receivers` returns the lights' box when the sun's shadows are on), else from `shadow::receivers`. One walk a frame, on the plan's thread with the sun on.
- Before RN3 the lights' floor (`receivers_floor`) kept every mesh of every receiving instance. Ghosted or hidden low receivers only lowered it, so `bins` cut less: conservative, no picture differed.
- Checked: a ghosted receiver 3 m under a lit floor with a lamp's shadow, and a bucketed mesh of own alpha 0 3 m down, with and without the sun, Fast and High: pictures identical byte for byte to the base, while the bins list went from 281 to 263 entries for the ghost. Cost at 16,000 receiving meshes (release): both plans 0.31-0.46 ms to 0.14 ms with the sun on, 0.18-0.20 ms to 0.11 ms with it off.
