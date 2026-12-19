---
type: Gotcha
title: "Item 6 paper A: tcm02 night windows, cameras, markers and the failed W gate"
description: "Why paper A's cameras are not the paper's 30° at 8 m, why its markers stand on the drawn floor and are self-lit, and how its Moonglow gate failed."
tags: []
status: stable
generated: { by: codex/gpt-6.3-astra, at: 2026-12-19T16:05:55Z }
touches: [crates/mg-corpus-tests/tests/client_render/item6a.rs, "crates/mg-render/src/renderer.rs:TileBucket"]
asks:
  - "why does paper A's gate fail"
  - why not 30 degrees at 8 m for tile buckets
  - why are item6a markers self-illuminated
  - "markers hidden under a tile's cobbles or walkway"
fingerprint: v3-f600a28186a189ed.2554c322b6d53ffb/dae40916eb167f0a/baeaf3f7cf96a9d0.88c4377e9142f195
created: 2026-12-12
author: August
---
* tcm02's keyed windows (c04_21 winpane01, f07_04 unlit01) stand on walls. A camera at 30° pitch and 8 m over each tile sees 0 px of them. item6a_cameras searched for the most pixels instead: W (tile 0) at feet (8.8, 4.6), facing 210, 13.75 m, pitch 40, about 14-15k px per pair; H (tile 6) at feet (19.5, 12.8), facing 70, 3.75 m, pitch 88, about 9k px per pair.
* Markers at night: lit only by the area's light, they read about 170, and the doctored control's gain of 0.8 pushes them under item6's 150 threshold for is(). selfillumcolor 1 1 1 keeps them findable.
* Markers laid on the walkmesh height hide under drawn floors that stand above it. c04_21's wall-top walkway is at z 10 with no walkable face. lay_markers now takes the first upward drawn face on each pixel's ray, flat under the whole square (floor_at, first_hit over tile_tris).
* Reproduction at the old entry view (the tile_bucket_night camera, Moonglow side only, after the TileBucket port): 507 and 520 px, doctored 10.06% and 10.35%. This matches the night run exactly.
* Gate (doctored control at most 5%, limit 10%): H passes, at 2.81% at worst. W fails: B0's (OwnAnimated) doctored picture is 11.20% unlike itself on B1/B0 and 5.04% on B0/B2, so B0's doctored set reads can't tell. By the owner's ruling paper A stops; item6a_moonglow stays red. Choosing cameras by the gate figure would loosen the gate.
* December 19, independent Moonglow controls only. Keep at least 1,600 telling pixels per pair and eight markers. Rank W on clean pictures by the worst 96th percentile of four-neighbor color change divided by pair separation. Keep the original distortion, thresholds, H and control. Of 719 views the winner at (8.8, 4.6), 230°, 27.5 m, pitch 55° failed B0 on B1/B0 at 5.58% of 3,677 pixels. The torch markers later established a 25 m maximum scripted distance. Restricting the same search to that range left 518 views. The winner at (8.8, 6.6), 230°, 25 m, pitch 55° failed the same check at 5.41% of 3,792 pixels. H passed both. Stop there. There is no new night client reading.
