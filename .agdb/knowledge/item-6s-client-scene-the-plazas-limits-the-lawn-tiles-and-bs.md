---
type: Gotcha
title: "Item 6's client scene: the plaza's limits, the lawn tiles and B's backdrop"
description: "What laying out a scripted client scene on tcn01 (item 6's papers B, C, D) taught: where ground markers can go, which tiles put scenery in the views, how close a backdrop must stand, and how Moonglow reads C's unweighted vertex."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-12T14:16:06Z }
touches: [crates/mg-corpus-tests/tests/client_render/item6.rs]
asks:
  - why are camera markers off the plaza not found in the client pictures?
  - why does a standing card see cobbles through its absent texture?
  - why does Moonglow draw the skin square with an unweighted vertex as half a square?
  - "which tcn01 tiles put grass, saplings or buildings into a scripted view?"
fingerprint: v2-65a1a9e7194f51cb
created: 2026-12-12
author: August
---
Laying out item 6 (client_render/item6.rs, papers B, C, D) on a 4x4 tcn01 area:

- Ground markers (flat squares 0.05 m up) are found only on the plaza: off it the ground sits at another height and a marker laid at z 0.05 is buried or floats. item6 keeps markers inside x 9-31, y 7-31 (MARKERS_IN).
- The stock layout's tiles (2,1), (1,2) and (2,2) put a sapling, grass tufts, buildings and a black void into the views. build() copies tile (1,1)'s Tile_ID and orientation over them (PLAIN_FROM, PLAIN). Moonglow's own grass must be off too (grass None): the client's settings have grass mode 0.
- B's absent reading (the card shows what is behind it) needs a flat backdrop right behind the row: at 0.6 m behind, the rays through a card's bottom reach the cobbles; at 0.1 m (B_BACK) every card pixel sees the backdrop, which item6_self_test asserts.
- The lava TXI has defaultheight before defaultwidth: compare TXI groups as sorted line lists, not in order.
- C's test square (one vertex with a white weights row) reads (a), about 0.54 red, in Moonglow, not (b): the renderer drops a skin's faces with a vertex no bone weighs (aafcb4df3, MDL-SKIN-030, as the game's programs put it at w 0). The share is above 0.5 because the square's top is nearer the eye. Whitespace weights are parsed as an unweighted row (mg_mdl::ascii::is_white_row), so the model is the one the paper means.
- Item 5 never moved the player by JumpToLocation (it started at the module's entry), so whether a jump lands exactly where asked is unproven; item6's judge voids a view whose MG_VIEW position is off by more than 0.01.
