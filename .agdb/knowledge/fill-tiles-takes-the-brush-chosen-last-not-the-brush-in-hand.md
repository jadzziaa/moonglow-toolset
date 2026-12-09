---
type: Decision
title: "Fill Tiles takes the brush chosen last, not the brush in hand"
description: "Why Fill Selected Tiles (BR96) fills with Palette::fill_brush (the terrain, tile or group chosen last) and how its terrain and block fills reuse the brush and place_tiles paths."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-09T23:13:40Z }
touches: [crates/mg-ui/src/tile_fill.rs, crates/mg-tiles/src/paint/fill.rs, crates/mg-ui/src/palette_view.rs]
asks:
  - why does Fill Selected Tiles use the last brush and not the one in hand?
  - how does a terrain fill differ from a block fill in mg-tiles?
  - "where is the fill's height taken from?"
  - why is a tile fill refused with a seam message?
fingerprint: v2-29e343502daf963a
created: 2026-12-09
author: augustaugur
---
Choosing a terrain, tile or group in the palette puts Select Tiles down and clears the selection (terrain_mode palette_ui, take_tool), and Select Tiles puts the brush down, so a brush in hand never coexists with selected tiles. FI-1 A (the palette is the chooser) is therefore built as Palette::fill_brush: tile_fill::remember copies a Terrain/Tile/Group tile_brush whenever one is chosen (palette_ui's change, tile_view's Paint with It), and it outlives the brush. Engine (mg-tiles paint/fill.rs, a child module of paint so it reads Grid's private blocked): fill_terrain paints every corner of the cells (cell_corners) with Grid::paint on a clone, applying each stroke (same as a Shift + drag), refused corners left, and cells whose lattice cell came back unchanged keep their old tile. fill_block repeats the block from the bounding rectangle's south-west corner in ONE place_tiles call; it must check the block's opposite sides first (place_tiles never compares fixed tiles with each other), drops a group a copy would cut, puts copies at flatten_height (FL-1 B, one copy; place_tiles adds the anchor cell's base, so the code subtracts it), and on refusal drops the blocked cells and retries as Grid::flatten does. The UI preview reuses tile_heights::overlay via app.fill_preview, shown while the menu row is hovered (pass stamp). view.refused fades after 1.2 s, so GPU UI tests cannot assert it after settle.
