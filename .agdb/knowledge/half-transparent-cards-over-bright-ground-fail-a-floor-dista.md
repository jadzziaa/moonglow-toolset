---
type: Gotcha
title: Half-transparent cards over bright ground fail a floor-distance measure; measure colored cards by chroma
description: "Why a control card's measured middle came out cut by day and whole at night, and the measure that holds for both."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-02T10:22:44Z }
asks:
  - "Why is a half-alpha card's measured middle off by 10 px?"
  - "How do I find a colored card's pixels in a lit picture?"
  - "Why did the day's c1a cards measure 2,112 px and the night's 4,126?"
created: 2026-12-02
author: augustaugur
---
Found 2 Dec 2026 (the tile run's positions.txt; code on branch tile-order-run, tile_bucket.rs).
- The rule 'a card's pixels are those off the floor's color by over 24 on the mean of channels' cut the day's c1a cards: the K1 bucket draws both at alpha 0.5, and over the bright day ground seen through them the upper half blended to (122, 77, 75), 20 off the floor's 71. At night the same rows were (80, 34, 23), 32 off, and the cards were whole. The judge's boxes, by geometry, were never cut.
- The measure that holds: a pixel is the card's where its chroma (the pixel less the mean of its channels) projects on the card color's chroma by over 15. A card of no chroma (gray, or a shared texture) keeps the floor rule. A card keyed to alpha 0 is measured in a picture that draws it.
- Day c1a then measured 4,098 and 4,111 px, 0.18 and 0.26 px off the paper's projection.
