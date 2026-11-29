---
type: Decision
title: "Shift Height: the tile border and shadows after a whole-area shift"
description: "What the client does with an area shifted whole (border follows at the edge tile's own height, lights and shadows unchanged), Moonglow's border fix, and why edge transitions used to stay behind."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-29T00:44:39Z }
touches: [crates/mg-area/src/border.rs, crates/mg-area/src/edit.rs, crates/mg-ui/src/area_reshape.rs, crates/mg-corpus-tests/tests/client_render/shift_height.rs]
asks:
  - "Does the client's tile border follow an area raised or lowered with Shift Height?"
  - "Are lights and shadows the same after shifting a whole area's tile heights?"
  - "Why did Moonglow's border vanish on a lowered area?"
  - "Why did area transitions on the area's edge not move when a tile was raised?"
fingerprint: v2-7671c97e2a642b4d
created: 2026-11-29
author: augustaugur
---
## Found (2026-11-28, client 89.8193.37, `reading_shift_height`)
- The client draws the tile border of an area shifted whole (+3 and -3 steps, ttr01) at the shifted height, with the same pieces: pictures equal to the unshifted ones but for the ogre's idle pose. So a border piece stands at the edge tile's own Tile_Height + the row's level, and the `+` (raised) terrain name comes from the tileset's corner heights alone, not Tile_Height.
- Moonglow's `border.rs` used tile height + corner as the level with `row.height.max(..)`: a lowered area's border stayed at 0 (15 m above, out of sight), a raised one took `Grass+` rows. Fixed: `sides()` gives set-relative corners, level = tile.height + row.height.max(min corner). Unit test `a_shifted_area_s_border_goes_with_it`.
- Lokey's question: lights and shadows (sun shadows, creature and placeable shadows, tile main/source lights, a lamp) are the same after a +3 shift in ttr01 and tic01 (pixel diffs at the noise of a repeat run).
- `mg_area::tile_at` returns None at x or y == the area's size: Aurora's transitions stand at their first point, often on the north/east edge, so `tile_height_edits` left them behind. Now `nearest_tile` (clamped) and each outline point by its own tile.

## Watch out
- In a test, `get_by_label("OK")` right after `open_shift` panicked in the look test (1400x900): take the last `query_all_by_label("OK")` and `click_pos`.
- The quiet lock is often held by frame-timing chains for an hour or more: start locked runs early, in the background.
