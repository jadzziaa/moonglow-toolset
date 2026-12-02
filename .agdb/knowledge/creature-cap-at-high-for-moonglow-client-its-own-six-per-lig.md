---
type: Decision
title: "Creature cap at High for Moonglow Client: its own six per light, off in the toolset"
description: "Why Renderer::cap_creature_light_shadows gives creatures a budget of six per light apart from the placeables' six, what of the client's was read, and what Renderer::for_view sets."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-29T09:53:55Z }
touches: ["crates/mg-render/src/shadow.rs:light_plan", crates/mg-render/src/renderer.rs, crates/mg-corpus-tests/tests/client_render/batch10.rs, crates/mg-ui/src/area_view.rs]
asks:
  - Do creatures and placeables share the High light-shadow cap of six?
  - Does the game client cap creature shadows from a lamp?
  - "What does Renderer::for_view set, and why does the area view call set_for_view?"
  - Why does a skin-only creature not count toward the creature cap?
fingerprint: v2-ec68ed3e9712b2e6
created: 2026-11-29
author: augustaugur
---
## Decided (2026-11-29, the owner's ruling on the renderer plan, Phase 0)
- Renderer::cap_creature_light_shadows (off by default; Moonglow Client turns it on; the toolset keeps every creature casting at High). On: at High, creatures (casts_light_shadows and not light_shadow_capped) are capped to MAX_CAPPED_LIGHT_SHADOWS (6) nearest each casting light, a SEPARATE budget from the placeables'/doors' six. Why separate: whether the client caps either is not settled (batch10_casting_lights MG_B10_CASE=ring, 12 armoires and a commoner: one armoire under 20 px, the commoner unread, unsupported; creature_ring, 2026-11-29, 12 commoners round one lamp: ten read clean within 0.002 of the fall, two unread, the one at (18.54, 20) under something darker, presumed the player's shadow, and the one at (24, 25.46) without a pixel of the client's plane; the reading counts Moonglow only over the client's pixels, so its 0 there says nothing; a limit of ten or eleven is not excluded; batch10 prints such rows), so the split is Moonglow's cost choice; separate means a creature walking up never switches a static crate's shadow off, furniture never hides creatures' shadows, and the toolset's placeable pictures are unchanged by the option.
- Both groups' nearest lists count only objects with a rigid caster (shadow::casts_rigid): at High skins cast nothing, and a skin-only one nearest the lamp would otherwise take a slot and cast nothing (placeables fixed 2026-11-29 on the coordinator's word; skin-only casters exist: stock plc_fish01-03, dwc_gen_07, tni_udoor_19-27).
- Renderer::for_view(gpu, format, samples) = new + set_for_view(true): game_background, textures_apart, volumes_apart on. The area view calls set_for_view(app.background_jobs) (false in tests). The Viewport3d renderer is shared with the model view and thumbnails, which toggle the flags around their frames, so a constructor alone could not be what the area view goes through. textures_apart does nothing without read_textures_apart(gpu, Some(assets)); one-shot pictures must stay on Renderer::new.
## Watch out
- Moonglow Client gets light_shadow_capped from mg-area's scene_live (non-creatures); a Client-built Instance must keep it for the two budgets to stay apart.
