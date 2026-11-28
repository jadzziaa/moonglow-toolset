---
type: Fact
title: "Aurora offers Raise/Lower from the tileset's palette ITP, not HasHeightTransition"
description: "Which tilesets' tiles palette offers Raise/Lower in Aurora, as read in the oracle on 2026-11-28, and what Moonglow does to match."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-28T20:53:22Z }
touches: [crates/mg-area/src/terrain.rs, crates/mg-module/src/tileset.rs]
asks:
  - Why is Raise/Lower missing from the tiles palette?
  - Does HasHeightTransition decide whether Aurora offers Raise/Lower?
  - When does Make Palette put raiselower in a tileset palette?
  - What does the palette show for a custom strref with no talk table?
fingerprint: v2-f9db3a4bf8a04ad8
created: 2026-11-28
author: augustaugur
---
Aurora read 2026-11-28 (zz_raiselower probe module in the oracle userdir; shots kept only locally). dag01 has HasHeightTransition=0 and lists raiselower in dag01palstd.itp: Aurora shows Black, Eraser, Floor and Raise/Lower. Base tdm01's ITP has no raiselower: no Raise/Lower. So the palette ITP decides; the .set flag does not. Moonglow had gated Brush::RaiseLower on set.general.has_height_transition in TilesetPalette::from_itp. Now any raiselower leaf is the brush. The made palette (mg_module::tileset::palette, Make Palette, mg tileset-palette) adds raiselower when the flag is set or any tile has a corner height > 0. El Grillo's trf01 has the flag at 0 and 1209 raised tiles. retile.rs still uses the flag for heights, and that is intended. A StrRef the talk tables lack shows the resref (or 'StrRef N' for a folder): an empty label fails kittest's accessibility check.
