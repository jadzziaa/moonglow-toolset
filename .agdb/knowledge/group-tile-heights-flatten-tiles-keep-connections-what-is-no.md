---
type: Gotcha
title: "Group tile heights (Flatten Tiles, Keep connections): what is not obvious"
description: "Why Grid::set_heights checks gaps only near what it moved, why a moved tile is checked against the lattice, why Flatten's retry treats cells already left out as outside, and why objects move by the walkmesh change, not by Tile_Height."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-09T14:14:08Z }
touches: ["crates/mg-tiles/src/paint.rs:set_heights", "crates/mg-tiles/src/paint.rs:flatten", crates/mg-ui/src/tile_heights.rs]
asks:
  - why does set_heights only check gaps next to changed corners
  - "is Tile_Height a tile's lowest corner"
  - why did Flatten Tiles keep everything when one tile was blocked
  - why do objects on a ring tile move a full step when Keep connections raises by one
fingerprint: v2-01e2966946551bae
created: 2026-12-09
author: augustaugur
---
- `Grid::set_heights` (BR93/BR94) refuses where two neighboring corners stay more than a step apart, but checks only pairs that touch a target or a changed corner. A whole-lattice check would refuse every stroke on an area Shift Height already split, and Raise/Lower (now `set_heights`' one-corner case) would stop matching its old strokes.
- A Placement's `height` is not always the cell's lowest corner: `TileIndex::fits` tries a tile with raised corners at lower heights too (a "raised everywhere" slope at height 0 is a flat tile at 1). So `moved_tile` shifts a kept tile by the change of the lowest corner and then checks `index.cell(p) == new cell`; tests must check the lattice, not `Tile_Height`.
- `Grid::flatten`'s retry (FL-2 B) removes the selected cells sharing a corner with a blocked cell outside the *current* selection. Comparing with the original selection stalls: a cell left out in an earlier pass blocks its neighbor, is not "outside", nothing is removed, and the loop ends with nothing flattened (`flatten_follows_the_cells_left_out`).
- OB-1 C (objects move by the change of the ground under them) differs from moving by Tile_Height on the base game's rural tiles: ttr01/tts02 slopes are banks, so a point on a ring tile can rise a full step while the tile's lowest corner stays 0. `tile_heights::ground_change` builds the old and new `walk::Ground` from the ARE (tile fields of the exact changes committed), falls back to the lowest-corner change where a tile has no walkmesh.
- Keep connections by 1 on a rectangle gives exactly the corner-by-corner plateau on every shipped tileset with heights (corpus `keep_connections_on_a_rectangle_is_the_plateau`): the row-order assumption for many targets' rules held there.
