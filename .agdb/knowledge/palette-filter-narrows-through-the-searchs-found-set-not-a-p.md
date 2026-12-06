---
type: Fact
title: "Palette Filter narrows through the search's found set, not a pruned palette"
description: "Why the palette's combined Filter (Settings::palette_filter, palette_groups::filter) narrows the list by a set of passing ResRefs fed into Tree.found (intersected with the search's), with Tree.searching kept apart, instead of pruning the Palette; and what that keeps working."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-06T05:36:57Z }
touches: [crates/mg-ui/src/palette_view.rs, crates/mg-module/src/palette_groups.rs, apps/mg/src/main.rs]
asks:
  - Why does the palette Filter not prune the palette tree?
  - What is the difference between Tree.found and Tree.searching in palette_view?
  - "Where are the Filter's group sorts cached and when are they made again?"
  - Why does a stale Filter group empty the palette instead of being dropped?
fingerprint: v2-18ad9d068633aa35
created: 2026-12-06
author: augustaugur
---
## Decided
- The Filter narrows like the search: the ResRefs that pass (filtered_for, cached per (kind, custom) in PaletteView.filters: each offered grouping's Grouping::sort kept until the palette Arc or the groupings' fingerprint change, the pass set until the chosen groups change) become Tree.found, intersected with the search's set (PaletteView.narrowed keeps the intersection's Arc stable, since MetaCache compares Arcs by pointer).
- A pruned Palette (the prototype's way) changes node indices: rows are keyed by path, open categories are remembered by index path (utp/standard/2.0) and Grouped.origin maps paths, so pruning broke remembered opens and the Custom palette's drop onto a category. The found set keeps every path.
- Tree.found means 'narrowed' (hide nodes with shown == 0, rows from found_at picks); Tree.searching means 'a search is typed' (every category opens, its open state is not remembered, the id salt differs). Before the Filter they were one flag; a filter alone must not open everything.
- Filtered, a group or category counts what it shows (meta shown / picks), the search keeps its old totals.
- A chosen group that names nothing now (renamed by a pull, TDoD's tool-written lists) stays as a grayed chip and matches nothing (owner's ruling 6A): dropping it would silently widen the palette.
- Measured on TDoD's 31,346 placeables (release, quiet lock, palette_filter_timing): sorts 117 ms, a change 2.0 ms, a still frame 0.5 ms.
## Watch out
- codemode's run_code has a global named log: a script declaring const log fails to parse and writes nothing.
- A Label's text is its accesskit value, not label: read label().or_else(value()) when scanning nodes by hand.
