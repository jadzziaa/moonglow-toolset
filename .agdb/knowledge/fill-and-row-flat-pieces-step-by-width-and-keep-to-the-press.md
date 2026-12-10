---
type: Decision
title: "Fill and Row: flat pieces step by width, and keep to the press's ground kind (FP-1, FP-2)"
description: "Why Paint's Fill and Row widen a flat piece's depth to its width and leave out pieces off the press point's ground kind, and the gotchas in tests (tile 72's press spots, ghosts, Row across water)."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-08T04:08:24Z }
touches: ["crates/mg-ui/src/paint_mode.rs:stepping", "crates/mg-ui/src/paint_mode.rs:row_to", "crates/mg-ui/src/paint_mode.rs:fill", crates/mg-ui/tests/app/paint_fill.rs]
asks:
  - why does a fill of paintings or signs leave gaps between rows
  - why does Fill or Row leave out pieces over a building or water
  - how do I lay a walkway across water with Row
  - where on tcm02 tile 72 is the street for a paint test
fingerprint: v2-a60bd8898a3ad427
created: 2026-12-08
author: augustaugur
---
## Decided (owner's rulings FP-1 A, FP-2 A, 2026-12-07, br86b)
- FP-1: `paint_mode::stepping` widens a piece's box across Y to its X width (about its middle) where depth < width / 4. Applied at the top of `fill` and `row`, so `fill_step`, the cap, `deepest` and a row turned 90 degrees all see it; placement by box middle does not move. Only depth-thin pieces: a piece thin in X (long the other way) is not covered by the ruling.
- FP-2: `row_to` uses the dab's `ground(view, from)` (BR81). `fill`/`row` skip a piece whose `ground(p)` is None but still advance and count it (`laid`), so the seed's picks and the other pieces' spots do not shift and an all-skipped stroke still ends. An empty stroke commits nothing (`commit` returns on empty pending).
- Consequence: Row no longer crosses water from the shore (pieces over DeepWater are left out); press on the water instead. Manual says so.
## Watch out
- tcm02 tile 72 (col 1, row 1): street is walkmesh 5.0 (Grass, walked) only for x >= ~15; west of 15 is a Nonwalk slope at 2-4 m. A press at (15, 10.2) lands at z 4.56 on the slope's kind and a fill lays nothing on the street. Press at x >= 15.5. The block (Nonwalk, 7.8) is about x 15.5-18.5, y 11.6-14.6; the street's walkmesh continues under the roof's overhang east of it.
- `area_view.pointer` is the drawn-geometry hit (roof 7.8, tower 8-16), not the walkmesh; `surface_at(p, pointer.z)` picks the face nearest that height.
- Pictures: shoot after the stroke is laid (ghosts do not render in kittest).
