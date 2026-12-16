---
type: Decision
title: "The selected creature's waypoint guide follows exact GIT tags in number order"
description: "Aurora route controls for a selected creature, the visibility rule in Moonglow, and why the route reads raw tags and live model positions."
tags: []
status: stable
generated: { by: agdb/0.2.1, at: 2026-12-16T07:26:47Z }
touches: ["crates/mg-ui/src/area_view.rs:walk_indices", "crates/mg-ui/src/area_view.rs:walk_route", crates/mg-ui/tests/app/waypoint_routes.rs]
asks:
  - "Why does a creature's line stop at a gap or skip a waypoint with different capitalization?"
  - Which waypoint wins when WP_Guard_01 occurs twice?
  - "How does the selected creature's route follow drags, retags and Undo?"
fingerprint: v3-491acf836a20638c.651a74cbcd9acf12.802bd815e35a3fd3.1495785d29cd5739/d515c2678fefa689/892eaa0734e6afc9
created: 2026-12-16
author: August
---
## Matching

Aurora controls on December 16, 2026 showed a line from the selected placed creature to WP_<tag>_01, _02 and _03, even with _03 closer and first in the GIT. Missing _04 ended it before _05. No loop or WN branch. WP_Scout_01 connected to Scout, WP_SCOUT_02 did not. Reversing duplicate waypoint records changed the endpoint to the new first one even when farther away.

Read the current area's GIT tag bytes directly. Lossy UTF-8 decoding of game bytes can merge distinct tags. Create Waypoint finds a free number across the module ignoring ASCII case, while the guide checks exact case in this area. The numbering uses at least two digits. The list length bounds reachable numbers even with an enormous suffix.

## Display

Use positions from the model being drawn so the guide follows a drag. Match the live document each frame with one creature selected. In Moonglow hiding either kind hides the guide too, even though Aurora kept the line with hidden flags. Each leg uses the existing near-plane clip and area painter under the handles. The guide has no pick target or document edits. Straight legs show tag order only. Scripts may choose a different starting point and the game handles obstacles.
