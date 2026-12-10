---
type: Gotcha
title: "Paint Fill stopped at its cap: a strip of small pieces (BR86)"
description: "Why Paint's Fill laid one strip of tightly packed placeables instead of the dragged rectangle (the 2,500-piece cap cut it row by row), how fill_step fixes it, and what was ruled out."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-08T01:39:46Z }
touches: ["crates/mg-ui/src/paint_mode.rs:fill", "crates/mg-ui/src/paint_mode.rs:fill_step", crates/mg-ui/tests/app/paint_fill.rs]
asks:
  - "Why does Paint's Fill fill only one row or strip instead of the rectangle?"
  - Why do filled placeables stand 5 cm apart in stacks?
  - What does FILL_MAX do to a fill of small pieces like dice or candles?
  - "Did BR81's ground change break Fill?"
fingerprint: v2-5c12f47eebf5136d
created: 2026-12-08
author: augustaugur
---
## Cause
`paint_mode::fill` steps each piece by its box (`(size + gap).max(ROW_STEP)`, ROW_STEP 5 cm) and broke out where it had laid `FILL_MAX` (2,500), row by row. Small pieces (dominoes, dice, coins, candles, cards) or a Gap that overlaps a piece need more than 2,500 over a few meters, so the fill stopped after its first rows: a strip about 1 m deep of pieces 5 cm apart ("one row with stacks of the PLC", builder report on 5.21.0). In Fill since 1.33.0 (957372594); the row-by-row cap is 207dff5ef.

## Ruled out
- BR81 (cb3cb9236): it changed only heights (`afloat`, the pointer's `floor_at`), never X or Y. Fill on flat grass with barrels, chairs, tables, beds, with snapping and Q/E turns, was always right.
- The unit tests of `fill` passed because they used 1 to 2 m pieces.

## Fix
`fill_step` finds by bisection the least step at which the rectangle takes no more than FILL_MAX pieces, raising the shorter step first, and `fill` lays at `max(own step, least)`. The cap stays as a backstop.

## Watch out
- Flat pieces (paintings, signs, ivy: a box about 0 deep) still stand 5 cm apart across rows when under the cap. That is their box. Whether to space them otherwise is the owner's decision, not ruled.
- To find such blueprints: a UI sweep over `game.resman.list(ResType::UTP)`, one Fill stroke each, undo between (about 80 s).
- Kittest pictures do not show see-through ghosts: count GIT positions after the stroke.
