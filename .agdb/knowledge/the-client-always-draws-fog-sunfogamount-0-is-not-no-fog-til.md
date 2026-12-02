---
type: Gotcha
title: "The client always draws fog: SunFogAmount 0 is not no fog (tile run's far row at 0.56)"
description: "Why a client picture is darker than Moonglow's far from the camera when the area's fog amount is 0."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-02T07:48:32Z }
touches: [crates/mg-corpus-tests/tests/client_render/tile_bucket.rs, "mg_area::fog_from"]
asks:
  - why does the client draw distant tiles darker than Moonglow
  - "does fog amount 0 turn the client's fog off"
  - why were tdm01 u06 and u07 at half brightness in the tile run
  - should a client comparison draw Moonglow with fog on
fingerprint: v2-2055117a2effee9d
created: 2026-12-02
author: augustaugur
---
On 2 Dec 2026 run A of the tile run showed tdm01_u06_01 and u07_01 (tiles 12 and 14, the far row) at 0.56 of Moonglow's brightness while u04 and the plain tile (row 2) were at 0.97. The cause was fog, not the models: the client always draws the area's fog, from 30 - FogAmount + (camera - 20) m to FogClipDist (mg_area::fog_from; 30 to 45 m here, black since SunFogColor 0), but tile_bucket.rs drew Moonglow with View { fog: false }. A Moonglow-only render with fog on (tile_bucket_day_fogged) matched the client on all four tiles (ratios 1.00-1.04, fit gain 0.97-1.00, offset under 2). Before blaming materials, map client/ours ratio by picture row: a ratio falling with depth past about 30 m of view depth is fog. Ruled out first by tabulating the models' meshes: no material, MTR, tilefade or light difference explains it.
