---
type: Decision
title: "High caps placeables' light shadows at six per light"
description: "Why High caps placeables' light shadows at six per light, how the count was measured, and the day-only trap in frame_perf's lamps area"
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-29T02:40:13Z }
touches: ["crates/mg-render/src/shadow.rs:light_plan", "crates/mg-render/src/scene.rs:MAX_CAPPED_LIGHT_SHADOWS", "crates/mg-ui/tests/frame_perf.rs:lamps_area"]
asks:
  - "Why do only some placeables cast a lamp's shadow at High?"
  - "Does the NWN client cap how many placeables cast a light's shadow?"
  - How was MAX_CAPPED_LIGHT_SHADOWS chosen?
  - "Why does frame_perf's lamps area show only one lamp casting?"
fingerprint: v2-5faa440237f1182d
created: 2026-11-29
author: augustaugur
---
At High, mg-render's light_plan caps placeables and doors (Instance::light_shadow_capped, set by mg-area for every non-creature) to the MAX_CAPPED_LIGHT_SHADOWS (6) nearest each casting light, by the owner's ruling 'high cost for placeables: cap' of 2026-11-28 (bound: about 1.5 ms with 3 chosen lights at 3440x1440). Whether the client caps them is NOT settled (batch10_casting_lights MG_B10_CASE=ring, 12 armoires round one lamp: the second had under 20 pixels and the commoner was unread, so "all cast" is unsupported). Gotcha: frame_perf's lamps area was day until DayNightCycle 0 was set (new_module's default environment cycles), so only the nearest lamp cast; the first cap measurement (3+N light maps instead of 9+3N) was void. Check the 'creatures the lights'' count (it is light maps, light-object pairs) before trusting a lights-shadow timing. Measured at night against the same 300 armoires casting none (close, 4x MSAA, quickest tenth): +0.3 (2), +0.75 (4), +0.9 to 1.1 (6), +1.25 to 1.6 (8), +11 uncapped. Fast and creatures are uncapped.
