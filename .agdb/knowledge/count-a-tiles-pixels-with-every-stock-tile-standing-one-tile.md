---
type: Gotcha
title: "Count a tile's pixels with every stock tile standing: one tile alone misses occlusion"
description: "Why a tile that tells its hypotheses apart alone can tell nothing in the run's scene, and how the tile run chose its places."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-02T10:22:37Z }
touches: ["mg_area::fog_from"]
asks:
  - Why did a tile with thousands of differing pixels alone give none in the full scene?
  - How should a client run choose where its stock tiles stand?
  - "Why were the night's places changed from (17, 12) to (13, 12)?"
fingerprint: v2-ac5f67c0ab380f2f
created: 2026-12-02
author: augustaugur
---
Found 2 Dec 2026 (the tile run; code on branch tile-order-run, tile_bucket.rs's tile_bucket_night_d1 and tile_bucket_places).
- D1 measured each candidate tile alone in each place: the pixels where two hypotheses' pictures differ there. It said f07_04 and c04_21 would both tell at night from (17, 12). In the full scene f07_04 at place 2 stood before c04_21 at 6 and took 151,462 of its 177,150 silhouette pixels; every B mask on c04_21 was 0. A box-height cover check (8.5 m) missed it: f07_04 is far taller.
- By day, u07 at 0 before u04 at 4 cut u04's A0/Aa pair to 41 px.
- The fix: tile_bucket_places builds the whole scene per configuration (all stock tiles and the control standing), gives each pixel to the nearest row's tile (owners_of) over the union of every hypothesis's silhouette, and counts each pair there, fog-masked. Choose places from that, never from D1. Of 48 night configurations only one kept both telling tiles over 400 px a pair (507 and 520 at least).
