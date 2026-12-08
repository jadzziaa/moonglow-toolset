---
type: Gotcha
title: "A paste's point on water: the height is fixed later, the horizontal place is not"
description: "Why a paste given the walkmesh point under a lake still puts a placeable on the water but in the wrong place, and which function gives the right point."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-08T23:07:58Z }
touches: ["crates/mg-ui/src/area_view.rs:paste_point", "crates/mg-ui/src/area_view.rs:pasted_places"]
asks:
  - Why does a pasted placeable over water not land under the pointer?
  - "How does the area menu's Paste choose its point on a lake?"
  - Does pasted_places already raise placeables to drawn water?
fingerprint: v2-4d267f686a42093f
created: 2026-12-08
author: augustaugur
---
pasted_places raises each placeable to the drawn water over its x,y (Ground::afloat), so a paste handed the walkmesh point (the lake's bed seen through the water) has the right height and looks correct in a height-only test. Its x,y are wrong: the ray meets the water surface before the bed. Take the point from paste_point(view, clip, screen pos), which uses AreaView::afloat_at, and test position, not only z. The menu keeps menu_pos beside menu_at for this. Add Light Here still takes menu_at (the bed) and puts its light 1.5 m above it: on Rural's water tile (bed -3.4, surface -1) at -1.9, 0.9 m under the surface (measured 2026-12-08, not changed).
