---
type: Fact
title: "Visual effects as the client draws them: size column, hooks by exact name, fired at a location"
description: "Which visualeffects.2da models the game client draws on an object or a location, where, and for how long, read in six client batches for the animated objects proposal's M4."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-28T14:53:29Z }
touches: [crates/mg-preview/src/vfx.rs, crates/mg-area/src/scene/effects.rs]
asks:
  - which Imp_Root size column does a small creature use
  - why is an effect not drawn on my placeable
  - why does an effect applied at a location vanish
  - what happens when a creature lacks the impact node
fingerprint: v2-82524a9856b017bd
created: 2026-11-28
author: augustaugur
---
Read 2026-11-28 in the client (animated_objects.rs reading_visual_effects_on_hooks .. reading_effects_fired_at_places; findings 'Visual effects: sizes, hooks and effects fired').
- Size: large takes L, huge H, either falls back to M; tiny/small/medium take M only. S is never read (the wiki wonders; it does not work). Medium takes no L/H (stoneskin). vfx::VisualEffect::root_for.
- Hooks by exact name by TARGET kind (not model classification; test pillars are classification character): placeable <name[4..]>_ground/_impact/_head_hit; creature head|headconjure|head_g, impact, ground = origin; door ends_with hhit/impc/grnd. Missing hook -> model not drawn at all (parrot has no impact; mgp_bbb_ground is not a hook). vfx::hook_node -> Option<Option<usize>>.
- Kept vs fired: on an object D, B or EMPTY Type_FD is kept (an empty cell is not F: custom rows without Type_FD vanished in Moonglow until Kind::of_cell defaulted to Duration). F/P fired. At a location EVERYTHING is fired whatever the duration type: a model with impact plays impact once and goes (its duration never plays); one without impact stays forever. vfx::sequence(.., fired), vfx::lasts.
- Not matched (deferred): inherit/inherit_local particles under an animated parent trail in the client (vdr_eleshield ring), blobs here; the client lets a gone model's particles live out.
- Method: sticks 3 m high with a color per column and an x offset per row; a tall stick's top leaves the client picture (heights told nothing in the first batch).
