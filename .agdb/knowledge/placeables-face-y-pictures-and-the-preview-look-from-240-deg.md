---
type: Decision
title: "Placeables face -Y: pictures and the Preview look from 240 degrees"
description: "Why thumbnails and the Preview see a placeable from yaw 240 (−Y) and a creature from 60 (+Y), how it was settled against the client and Aurora, and that some custom placeables are turned in their content."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-29T08:42:40Z }
touches: ["crates/mg-ui/src/model_view.rs:front_yaw", "crates/mg-ui/src/model_view.rs:thumbnail_yaw", crates/mg-ui/src/appearance_gallery.rs]
asks:
  - "Why do palette thumbnails show a placeable's back?"
  - Which way does a placeable model face at Bearing 0?
  - "Is a backwards custom placeable picture Moonglow's fault or the model's?"
  - Which camera yaw does the Preview open on for a placeable?
fingerprint: v2-70a8de1e6c190cfe
created: 2026-11-29
author: augustaugur
---
Settled 2026-11-29 (owner's report: the Palette's Gallery showed some custom placeables, and stock thrones and chairs, from behind).

- Convention: creatures face +Y; a placeable at Bearing 0 faces −Y. The game client (a scratch module, thrones and chairs placed at Bearing 0, camera SetCameraFacing 90 looking north) shows their fronts; Aurora's Placeable Properties preview shows Throne, Throne - Good and Throne, Wood from the front; Aurora's area arrow for a new placeable points south. Moonglow's area view and placement ghost already matched the client (they draw by Bearing).
- The fault was Moonglow's: thumbnails (`draw_composed`, `usual` 60 degrees) and the Preview (`ModelView::open`, 60) looked from +Y for everything. The `best` side heuristic (vertex normals, x1.5) happened to flip some (Throne - Good, the evil throne) to the front, so stock looked mostly fine and the bug hid.
- Fix: `front_yaw(placeable)` 240 for placeables, 60 otherwise; `Source::is_placeable` (UTP resource, placed placeable, Appearance{UTP}); `Pictured::Placeable(mdl)` for placeables.2da rows' models (Appearance Gallery, the Appearance row's hover picture), since an MDL alone can't tell. Light turned by yaw − 60 so the seen side is lit (ModelView keeps `lit_from`). Doors, items, tiles untouched (no evidence). No disk cache of thumbnails exists (memory only), so nothing to version.
- Content that differs: some custom placeables are modeled off the convention (a quarter turn from it, along Y, or lying flat). That is the model's, not Moonglow's.
- Watch out: `mgv render --view front` already uses −Y for placeables; for a bare model prefer `--yaw=-90` (note the `=`, a leading minus is read as a flag otherwise).
