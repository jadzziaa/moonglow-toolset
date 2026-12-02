---
type: Decision
title: Creature and light shadows behind the Shadows button
description: "How the client's Creature Shadow Detail and lights' shadows work (by night the three casting lights nearest the player, by day the nearest; creatures, doors and dynamic placeables cast, how many is not settled) and how Moonglow reproduces them, with costs, rejected approaches, and buffer and menu pitfalls."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-29T23:56:02Z }
touches: [crates/mg-area/src/scene.rs, crates/mg-render/src/shadow.rs, crates/mg-render/src/scene.rs, crates/mg-ui/src/area_view.rs]
asks:
  - "Why does an ogre cast no sun shadow when Creature Shadow Detail is set to Fast or Off, while tiles still do?"
  - "Which lights cast a creature's shadow, and why does a flame placeable with radius 7 cast none?"
  - My sun and light shadow passes both render with the last written params; why does a shared queue.write_buffer buffer cause this?
fingerprint: v2-651d321f82c09e8c
created: 2026-10-28
author: August
---
## Decided
- The client's Creature Shadow Detail (graphics.shadows.creatures.mode: 2 Best, 1 Fast, 0 Off) governs every dynamic object: at Best an ogre and the dynamic armoires cast the sun's shadow; at Fast/Off none of them do, while tiles and static placeables still cast (environment shadows). Moonglow's menu maps Sun and Moon Shadows to tiles + static placeables and Creature Shadows to creatures + dynamic placeables + doors.
- Light shadows in the client (measured on tic01 with lamp posts, placeables.2da row 73; the which-lights part superseded 28 Nov 2026: by night the 3 casting lights nearest the player cast, by day the nearest alone, how many creatures each casts not settled (29 Nov); see lights-shadows-every-creature-casts-atlas-kept-tiles-screen): each creature casts a shadow from its light with `shadow 1` and radius >= 10 (fx_placeable01's; fx_flame01's radius 7 casts none), lifted by the light's `verticaldisplacement` (3 m for placeable lights; without it the shadow was twice as long), only when the area has no sun/moon shadows at that time; dynamic armoires cast none from lamps (wrong: read again 28 Nov, dynamic placeables and doors cast too, how many not settled, static placeables none, a lamp post none from its own lamp; Moonglow matches since 28 Nov, PointLight.object). Darkness = opacity x plane fade (0.14 at 30, 0.49 at 100), not min() as the sun's. max-casting-lights 0/1/3 changed nothing with one creature.
- Moonglow (Oct 2026; since Nov an atlas, every creature, a map per casting light that reaches it): per creature a 512² perspective map from its light; one darkening pass. Skinned casters use a skinned depth pipeline reading the caster's bones from a storage buffer (bones computed like the main draw loop: to_skin * pose[b] * inverse_bind).
- Light Shadows default on: 16 creatures cost +0.6 ms at 3440x1440 4x MSAA; creatures in the sun map < 0.1 ms.
## Tried and ruled out
- Cube shadow maps for the lights: not needed, a creature's shadow from one light fits a perspective cone around it.
- Measuring the lamp shadow against the day_off capture: day_off has the lamp shadow; the baseline is the same lighting with Creature Shadow Detail Off.
## Watch out
- egui's Popup with CloseOnClickOutside closed a held-open menu at the hold's release (a click on the button, outside the popup): `held_menu` ignores clicks on the release frame. Walkmesh… had the same bug.
- The sun map and the light maps need separate caster/param buffers: queue.write_buffer runs before the submitted commands, so a shared buffer gives both passes the last write.
