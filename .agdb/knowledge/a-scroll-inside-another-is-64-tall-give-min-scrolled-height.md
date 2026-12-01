---
type: Gotcha
title: "A scroll inside another is 64 tall: give min_scrolled_height, from the panel"
description: "Why a list in a scrolled panel is 64 points tall whatever max_height says, and how Tile Properties' lists take their height from the panel"
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-01T09:32:01Z }
touches: ["crates/mg-ui/src/tile_select.rs:all_tiles_pictures"]
asks:
  - why is a nested ScrollArea only 64 points tall
  - "how tall is All tiles' list in Tile Properties"
  - why does max_height not hold a list open inside a scroll
  - why does a list grow as its panel scrolls
fingerprint: v2-d2a15a3cad88f692
created: 2026-12-01
author: augustaugur
---
A vertical ScrollArea inside another gets the room left under it and not its max_height, down to egui's min_scrolled_height of 64; max_height is only a ceiling. Tile Properties' All tiles and Textures were as short as 64 with max_height(240) and (320). Give min_scrolled_height too, and take the height from the panel (clip_rect().height(), less the rows over the list): a height taken from the cursor grows with the panel's scroll. Leave some of a short panel beside the list, or the wheel can't reach the panel's scroll.
