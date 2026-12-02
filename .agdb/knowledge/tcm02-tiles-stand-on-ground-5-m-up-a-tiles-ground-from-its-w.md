---
type: Gotcha
title: "tcm02 tiles stand on ground 5 m up; a tile's ground from its walkmesh"
description: "Why client-render tests on tcm02 put the camera and cards under the floor, and how the tile run (branch tile-order-run, tile_bucket.rs) reads a tile's ground height from its WOK."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-02T10:22:32Z }
asks:
  - Why are the cards hidden in a tcm02 night picture?
  - How do I find the ground height of a tile model?
  - "Which tcm02 tiles change between bucket hypotheses at the tile run's camera?"
  - Why did the dry cases all exit 10 after foreign-loading?
created: 2026-12-02
author: augustaugur
---
Found 2 Dec 2026 (the tile run, phase 2; the code is on branch tile-order-run, never merged: crates/mg-corpus-tests/tests/client_render/tile_bucket.rs's ground and tile_bucket_night_d1).
- tcm02's tiles have their walkable ground at z = 5.0-5.2 m in the model, not 0 (every flat grass tile's walkmesh is at 5.0). Code that put feet, cards and camera at z 0 drew the camera low over a floor that hid everything; the first 'plain' tile by alpha rules alone (tcm02_b20_04) was also all water. tdm01 is at 0.
- ground() in tile_bucket.rs: of the WOK's faces with surfacemat.2da Walk 1 and normal within 25 degrees of up, the 0.1 m level covering the most area. Max/min vertex heights are useless: tcm02 walkmeshes hold walls 5-32 m high. Pick a plain tile by the .set corners (one ground terrain, heights 0) plus that ground, fewest vertices.
- D1 at the run's camera (tile_bucket_night_d1): c02_13 never differs; c04_21 and s12_03 do; a tall tile in front hides the one behind it. Place matters: counts differ widely between places. (D1 counts a tile alone: see the note on occlusion.)
- The runner's dry.sh foreign-loading case starts a setsid stand-in client (tbnw 60) on purpose, never stopped; it outlives the case, so later cases refused 'A CLIENT RUNS' (exit 10). The next runner waits until ps -C tbnw lists none.
