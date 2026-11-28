---
type: Decision
title: "The Outliner folds to its header (Taro49, option B): one fold, the tree follows while folded"
description: "How the Left Dock's Outliner chevron works: Settings::outliner_folded reuses the short-dock fold in shell::left_dock, Outliner::folded as drawn gates tree::follow_selection and F6, and the header-end slot shared with the dock's fold button."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-28T21:20:16Z }
touches: ["crates/mg-ui/src/shell.rs:left_dock", "crates/mg-ui/src/shell.rs:fold_outliner", "crates/mg-ui/src/outliner.rs:header_end", "crates/mg-ui/src/tree.rs:follow_selection", "crates/mg-ui/src/settings.rs:Settings"]
asks:
  - Why does the module tree follow the selection again although the Outliner is there?
  - "Where is the Outliner's fold kept, and is it per editor?"
  - "Where do I add a button to the Outliner's header in the Left Dock?"
  - "Why did the Tab order of the Outliner's header change?"
fingerprint: v2-2684e4f8bb4bad11
created: 2026-11-28
author: augustaugur
---
## Decided
- Owner's rulings 2026-11-28 on Taro49's report (browsing areas beside the Outliner is unhandy): option B, a chevron at the end of the Outliner's header folds it to that header; while folded, the module tree follows the selection again. While it shows, the 2026-11-14 ruling (tree stops following) stands.
- One bool for every editor that brings the Outliner (area, conversation, table, NUI, tileset, hak, factions): `Settings::outliner_folded`, skip-serialized when false, cleared by Reset Layout, by `show_dock_panel(Panel::OUTLINER)` and by the folded dock strip's Outliner button. Not per listed kind as the seams are.
- The fold reuses the short-dock fold in `shell::left_dock`: `folded = short || settings.outliner_folded`; the seam is not written while folded, so unfolding brings back the height kept.
- `Outliner::folded` is the fold AS DRAWN (chevron or short dock), reset at the top of `left_dock` and set before the upper panel is drawn, because `tree_rows` calls `follow_selection` inside it in the same frame. It gates `follow_selection` and F6 (`step_pane`).
- No jump on fold: the tree follows from the next selection change (a builder folds to browse the tree).
- Folding with the Outliner's keys (Keys::Outliner, or Keys::Marks of the docked owner) gives them to the panel over it (`shell::fold_outliner`).

## Watch out
- The header's end slot is `outliner::header_end(ui, window)`, drawn by every Outliner header (also `nui_view::panels::layers`, both its paths). It is the dock's fold button when the Outliner is alone in the dock (`alone`) and the chevron under the tabs (`ui`); never in a floating window's pane. A new Outliner contents must call it last among its header tools.
- The chevron is a Tab stop after Collapse All: `tab_goes_through_the_outliner_by_named_stops` lists it.
- While short, the chevron is drawn disabled (folded look) with a tip saying the dock is too short.
