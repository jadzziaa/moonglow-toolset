---
type: Decision
title: "Grid Subdivide: squares at each tile's level, density fade, 10 m identical, unfolded Grid is a held toggle"
description: "How the area view's Overlays › Subdivide draws and is laid out, why its alphas and fade are what they are, and what must stay identical at 10 m."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-06T05:16:55Z }
touches: ["crates/mg-ui/src/area_view.rs:tile_grid", "crates/mg-ui/src/area_view.rs:grid_lines", "crates/mg-ui/src/area_view/header.rs:grid_toggle", "crates/mg-ui/src/area_view/header.rs:grids_on_lines"]
asks:
  - how are the grid subdivisions drawn and faded
  - why do the grid squares disappear when zoomed out
  - why is the Grid toggle a held menu in the wide area header
  - which Snap values land on the grid lines
fingerprint: v2-287712a3ffb21890
created: 2026-12-06
author: augustaugur
---
- `tile_grid` (pure; `grid_lines` feeds it tiles at `Ground::tile_level`, pitch, and a `GridScreen` built from the orbit and the picture's own (w, h) in render-target pixels, not `projector()`'s egui points) draws tile outlines exactly as 5.18.0 when squares == 1: same order, same colors (unit test compares to a verbatim copy of the old code). Squares' lines are appended after all outlines, so n = 1 output is byte-identical.
- Subdivided: tile alpha 0.35 from above (GRID_TILE_SUBDIVIDED), squares 0.6 of it (GRID_SQUARE_SHARE). The brief proposed 0.4 (alpha 0.14); on Chapter1 `graveyard` (dark rural grass, pitch 0.85) that was only just visible, 0.6 read. Pictures: `--test app grid::grid_looks --ignored` (MG_GRID_TAG, MG_GRID_SQUARES), target/test-output/grid-subdivide/.
- Density fade per tile: middle and one step along x and y projected, fewer pixels; 0 below 6 px, 1 above 14 px. A tile whose middle (or a step point) is behind the near plane keeps them whole (`gap` None → 1.0). Tiles faded to 0 push no lines (keeps the list small far away). Also × (1 − red blend), and fog via line.wgsl like all scene lines. None at the area's foot.
- `Drawn::grid` is `Option<u8>` (squares while drawn): any grid setting must enter Drawn or the kept picture is not redrawn. Camera and size are already in Drawn, so the density fade needs nothing more.
- Header: a plain `Popover::custom` row stops the popover unfolding; Subdivide is `.custom(...).folded_only()`, and the unfolded row gets `unfolded_only("Grid", grid_toggle)` (click toggles, hold/right-click menu with Grid and the sizes, like Walkmesh/Shadows), so header widths and yield tests are unchanged. The combo is named "Subdivide grid" because the row's label "Subdivide" would make two accesskit nodes with one label.
- Snap tip lists steps that divide the square's side (every line reachable): `grids_on_lines`. 5 m on 2.5 m squares lands on lines but skips every other one, so it is not listed.
- frame_perf `FRAME_GRID_SQUARES=N` sets Subdivide; area092 (784 tiles), medians of 3 runs: CPU within noise, GPU +0.03 to 0.07 ms in the close views at 1 m. One run is not enough: a single close-wheel sample read 2.32 ms against 1.60 ms median.
