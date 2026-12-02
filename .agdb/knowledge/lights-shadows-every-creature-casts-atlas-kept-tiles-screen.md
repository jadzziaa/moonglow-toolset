---
type: Fact
title: "Lights' shadows: creatures, doors and dynamic placeables cast; one light by day, three by night"
description: "How Moonglow's cap on the lights' shadows was lifted, which lights the client casts from (three nearest the player by night, the nearest by day), which kinds cast (creatures, doors, dynamic placeables; not static ones, not a post from its own lamp; how many the client casts is not settled), how Moonglow does it and what it costs."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-29T23:56:02Z }
touches: [crates/mg-render/src/shadow.rs, crates/mg-area/src/scene.rs, crates/mg-corpus-tests/tests/client_render/batch10.rs, crates/mg-ui/tests/frame_perf.rs]
asks:
  - Why do only some lamps cast creature shadows in the client?
  - "Do placeables and doors cast shadows from lamps, and does a lamp post shadow itself?"
  - "How many creatures can cast a light's shadow in Moonglow, and how is the atlas laid out?"
  - What does a dynamic placeable near a lamp cost at Fast and High?
fingerprint: v2-53f461d682d4fb38
created: 2026-11-27
author: augustaugur
---
## Decided (26 Nov 2026)
- Moonglow: every creature in a casting light's reach casts (how many the client casts is not settled, 29 Nov: 24 of 24 by eye, picture not kept) (crates/mg-render/src/shadow.rs): one Depth32Float atlas of square tiles, 512 texels up to 64 maps (4096 squared at 8 across), then smaller tiles (256 / 128 / 64), MAX_LIGHT_SHADOWS = 4096 (64 MiB at most). Grown only when it must (LightMaps::hold, a new id that rebuilds the darken bind group).
- Tiles are kept (HeldTile: light matrix, caster keys, bones relative to the creature's first) and drawn again only when that changes. One pass, a viewport and scissor per tile, a stale tile cleared by a depth-only triangle; the whole atlas with LoadOp::Clear when every tile is stale, and `held` reset then (an advisor-found bug: tiles past the plan's count still counted as held).
- Creatures stay in scene order so tiles keep their place; sorted by distance to the camera's target only past 4096.
- The darkening reads per 32-pixel screen square the maps whose light-view box reaches it (CPU counting sort, storage buffer), the box cut at the receivers' lowest height (receivers_floor); a box partly behind the eye goes into every square. Early exits: a >= cap, or with one casting light, shade >= 1. These took 500 creatures close up from 6.5 to 2.8 ms.
## Client findings (superseded 28 Nov 2026)
- Which lights cast: by NIGHT the max-casting-lights (3 default; the setting is honored, 1 and 2 checked) shadow-casting lights nearest the player; by DAY only the nearest, whatever the setting. One creature casts from 2-3 chosen lamps that reach it, and dynamic placeables (lamp posts) cast too (how many one light casts is not settled, 29 Nov). Distance to the light's place incl. LightOffsetX/Y (0.004, 0.011), which breaks ties. Camera eye, room (tic01/ttr01), lamp height, creature (commoner/ogre) change nothing. batch10_casting_lights (MG_B10_CASE six_tic|six_ttr|two_tic|two_high|equal_we, MG_B10_DAY, MG_CASTING_LIGHTS, MG_B10_CREATURE), reading_light_shadows (MG_B3_VIEW, MG_B3_NIGHT).
- batch6_light_shadow_ring's one-of-six lamps (and max-casting-lights 1 vs 3 alike) was right: batch6 is BY DAY. batch3's equal pairs (one lamp) also by day.
- Moonglow since 28 Nov (owner's ruling 'several lamps: read and match', replacing 26 Nov 'each creature its own nearest lamp'): shadow::casting_lights(lights, camera.target, scene.light_shadows_by_day) and one map per (creature, chosen light that reaches it); mg-area sets light_shadows_by_day = !view.night. Within 0.0025 of the client.
## Who casts (28 Nov 2026, owner's ruling 'placeable lamp shadows: match'; batch10_casting_lights kinds/overlap)
- Client: creatures, doors and DYNAMIC placeables cast a chosen light's shadow (how many of each is not settled, 29 Nov); static placeables none; a lamp post none from its own lamp (seen in the picture only: the per-lamp rows can't attribute it, the lamp is 1 cm from the post and rows under 20 px are dropped). One object's shadows from two lamps overlapping: the client lays the DARKER (High fixed with the lights' mask, see highs-light-shadow-volumes-...).
- Moonglow: mg-area's from_lights = Creature | Door | Placeable && !is_static. PointLight.object (pub, new) = the object the light belongs to; mg-area sets it for an object's lights; light_plan skips a light whose object == the caster's object. The ball test in reaches() did NOT exclude a post's own lamp: frame_perf's lamp light is 2.12 m from the post's box middle, radius 1.79, so the post planned an unseen map and the whole lights' pass ran for it (+0.46 ms Fast, +1.0 High with nothing else near).
- Cost (frame_perf FRAME_LAMP_PLACEABLES armoires 0.6 m apart round 1 lamp, 3440x1440 close, Shaders on, quickest tenth): Fast 0/20/100 0.43/0.95/1.15 vs creatures-only build 0.43/0.44/0.47 (the pass ~0.5 ms, then little; still objects' maps kept); High 0.43/2.8-3.0/6.6 vs 0.44/0.48 (volumes' fill to shadowradius, kept volumes already). Machine was shared: some runs read a 0.0 quickest tenth (a glitch) - take the other run.
## Watch out
- frame_perf's creatures animate, so their bones change and every map is drawn again each frame (its line prints "N of their maps drawn again"); kept tiles help only at rest.
- Timing the 16-cap path in process (hooks MG_VAR=cap16 via target/ab/hooks.py, never committed) on alternate frames thrashes tiles and GPU clocks in big scenes; trust the A/A round for absolute figures there.
- Sixteen lamps of 500: close-up time grows as frame_perf's camera turns (2.6 to 4.9 ms), so its median is far above its tenth. That is the view, not thrash.
- High (stencil volumes) costs about 0.1 ms per casting creature close up (100: 11.6 ms): each volume reaches the light's radius. Not capped, by the owner's ruling of 2026-11-26; the cost is kept in deferred "Shadows" as the record (the owner kept it 28 Nov; at most 3 lights cast now).
- Plain FRAME_PARTS takes one part's name; '|' lists only work with the hooks' FRAME_PARTS_ONLY.
