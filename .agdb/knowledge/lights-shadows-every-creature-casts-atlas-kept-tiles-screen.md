---
type: Fact
title: "Lights' shadows: every creature casts (atlas, kept tiles, screen squares); one light by day, three by night"
description: "How the lights' shadow cap of 16 was lifted (Nov 2026), which lights the client casts from (by night the three nearest the player, by day the nearest) and how Moonglow matches it, how it was timed, and the owner's rulings."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-28T21:17:49Z }
touches: [crates/mg-render/src/shadow.rs, crates/mg-corpus-tests/tests/client_render/batch10.rs, crates/mg-corpus-tests/tests/client_render/batch6.rs, crates/mg-ui/tests/frame_perf.rs]
asks:
  - Why do only some lamps cast creature shadows in the client?
  - "How many creatures can cast a light's shadow in Moonglow, and how is the atlas laid out?"
  - "Does the client cast a creature's shadow from more than one lamp, and does day or night matter?"
  - Why does frame_perf draw every light map again each frame?
fingerprint: v2-f7f3a2da64e0bdb8
created: 2026-11-27
author: augustaugur
---
## Decided (26 Nov 2026)
- Every creature in a casting light's reach casts (crates/mg-render/src/shadow.rs): one Depth32Float atlas of square tiles, 512 texels up to 64 maps (4096 squared at 8 across), then smaller tiles (256 / 128 / 64), MAX_LIGHT_SHADOWS = 4096 (64 MiB at most). Grown only when it must (LightMaps::hold, a new id that rebuilds the darken bind group).
- Tiles are kept (HeldTile: light matrix, caster keys, bones relative to the creature's first) and drawn again only when that changes. One pass, a viewport and scissor per tile, a stale tile cleared by a depth-only triangle; the whole atlas with LoadOp::Clear when every tile is stale, and `held` reset then (an advisor-found bug: tiles past the plan's count still counted as held).
- Creatures stay in scene order so tiles keep their place; sorted by distance to the camera's target only past 4096.
- The darkening reads per 32-pixel screen square the maps whose light-view box reaches it (CPU counting sort, storage buffer), the box cut at the receivers' lowest height (receivers_floor); a box partly behind the eye goes into every square. Early exits: a >= cap, or with one casting light, shade >= 1. These took 500 creatures close up from 6.5 to 2.8 ms.
## Client findings (superseded 28 Nov 2026)
- Which lights cast: by NIGHT the max-casting-lights (3 default; the setting is honored, 1 and 2 checked) shadow-casting lights nearest the player; by DAY only the nearest, whatever the setting. Each chosen light casts every creature in its reach (one creature from 2-3 lamps), and dynamic placeables (lamp posts) too. Distance to the light's place incl. LightOffsetX/Y (0.004, 0.011), which breaks ties. Camera eye, room (tic01/ttr01), lamp height, creature (commoner/ogre) change nothing. batch10_casting_lights (MG_B10_CASE six_tic|six_ttr|two_tic|two_high|equal_we, MG_B10_DAY, MG_CASTING_LIGHTS, MG_B10_CREATURE), reading_light_shadows (MG_B3_VIEW, MG_B3_NIGHT).
- batch6_light_shadow_ring's one-of-six lamps (and max-casting-lights 1 vs 3 alike) was right: batch6 is BY DAY. batch3's equal pairs (one lamp) also by day.
- Moonglow since 28 Nov (owner's ruling 'several lamps: read and match', replacing 26 Nov 'each creature its own nearest lamp'): shadow::casting_lights(lights, camera.target, scene.light_shadows_by_day) and one map per (creature, chosen light that reaches it); mg-area sets light_shadows_by_day = !view.night. Within 0.0025 of the client. Not done: dynamic placeables casting lights' shadows (deferred 'Shadows', the owner's call for cost).
## Watch out
- frame_perf's creatures animate, so their bones change and every map is drawn again each frame (its line prints "N of their maps drawn again"); kept tiles help only at rest.
- Timing the 16-cap path in process (hooks MG_VAR=cap16 via target/ab/hooks.py, never committed) on alternate frames thrashes tiles and GPU clocks in big scenes; trust the A/A round for absolute figures there.
- Sixteen lamps of 500: close-up time grows as frame_perf's camera turns (2.6 to 4.9 ms), so its median is far above its tenth. That is the view, not thrash.
- High (stencil volumes) costs about 0.1 ms per casting creature close up (100: 11.6 ms): each volume reaches the light's radius. Not capped, by the owner's ruling of 2026-11-26; the cost is kept in deferred "Shadows" as the record (the owner kept it 28 Nov; at most 3 lights cast now).
- Plain FRAME_PARTS takes one part's name; '|' lists only work with the hooks' FRAME_PARTS_ONLY.
