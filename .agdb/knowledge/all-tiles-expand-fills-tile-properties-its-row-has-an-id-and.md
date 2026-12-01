---
type: Decision
title: "All Tiles' Expand fills Tile Properties; its row has an id and a width of its own"
description: "How All Tiles' Expand and Collapse work in Tile Properties and what its row needs to keep focus and width"
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-01T10:46:41Z }
touches: ["crates/mg-ui/src/tile_select.rs:all_tiles_row"]
asks:
  - how does Expand in Tile Properties work
  - why does a button lose the keyboard focus when rows over it are hidden
  - why is a right-aligned button cut off in Tile Properties
  - "why has Variant's list no Expand"
fingerprint: v2-39260fcf3d47e3cc
created: 2026-12-01
author: augustaugur
---
Tile Properties' Expand (Settings::all_tiles_expanded) is All Tiles' alone: the switch off or a group's tile shows the panel whole and keeps the choice, Reset Layout ends it. Not Variant's: it would need a choice of its own. The row is in a scope with a fixed scope_id, or the keyboard's focus is lost as the rows over it come and go; its width is the content's max_rect before the grids, which widen the ui past the panel at 280 (the loops' names are cut off there) and cut the button off. Expanded, F6's first control is the switch. After Collapse the panel is scrolled to the row in the next frame, the first drawn whole.
