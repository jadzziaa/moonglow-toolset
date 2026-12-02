---
type: Decision
title: "The Areas list dragged to the pane's foot; Open Out is the hidden state"
description: "How the Areas well's line goes past the fitted height to the pane's foot, where the groups hide, and why Open Out is that hidden state (Settings::areas_hidden, tree::groups_hidden), without 5.7.0's two scroll bars."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-02T02:01:55Z }
verified:
  - { by: agdb/0.2.0, at: 2026-12-01T23:14:28Z }
  - { by: agdb/0.2.0, at: 2026-12-02T00:59:12Z }
  - { by: agdb/0.2.0, at: 2026-12-02T02:01:55Z }
touches: ["crates/mg-ui/src/tree.rs:under_the_well", "crates/mg-ui/src/tree.rs:groups_hidden", "crates/mg-ui/src/settings.rs:areas_hidden"]
asks:
  - why do the groups under a tall Areas well scroll by themselves
  - how does dragging the Areas line to the foot hide the groups
  - "why are the module tree's groups hidden by default under Open Out, and shown with few areas"
  - "what did 5.8.0's cap on the Areas well protect"
fingerprint: v2-5573cb8a58f8fef3
created: 2026-12-01
author: augustaugur
---
Owner's rulings of 2026-12-01 on El Grillo's report: 'Area list should be draggable to the bottom of the pane, where it will auto hide as if the grip was double clicked', then 'Areas drag: in Open Out too, the line at the bottom'. Open Out (AreasHeight::Open, the default, not written) is now the hidden state: Settings::areas_hidden() = areas_alone || height == Open; set_areas_hidden(false) turns Open into Fit (5.11's opened out has no height). Nothing is rewritten on reading, so 5.11 files read as written (test the_areas_settings_of_5_11_read_after_the_update). Hide Other Groups is gone from the menus; Open Out on them sets areas_alone, keeping the height for the way back. The old Open layout (areas as tree rows, the tree scrolling) is deleted. UI tests on other subjects get Fit through common::shown (app_with, Mode::settings, open_game_app): with the default every group under Areas is hidden. Show in Module Tree on a non-area shows the groups; a tab chosen or the Filter does not (El Grillo's point 2). 5.8.0's cap kept off 5.7.0's fault: the well past the tree's view, its scroll bar beside the tree's, the groups only at the end of the tree's scroll. Now Rows(n) over the fitted rows is 'tall' (tree_rows): Areas is laid out, then the other groups in under_the_well, a ScrollArea from the well's foot to the tree's foot, so the tree never scrolls. Its child ui takes the tree's scope_id: TreeGroup's open states are make_persistent_id, keyed by scope. Tall is decided by all the areas' height as last laid out unfiltered (well_content, a temp by module), so the Filter leaves the line. Over well_most (WELL_SNAP_ROWS short of the foot) the drag hides and puts areas_height back to what it was at the press. Pressed on the bar, the drag starts at well_room rows. Then 'Areas default: C': opened out by default (Open, areas_alone false) and every area fitting with the groups shown (all the areas' rows, unfiltered, within the fitted well's rows with every group), the groups show as Fit would: tree::groups_hidden, decided in tree_rows and kept in the tree-groups-hidden temp for the bar and the handle drawn after (shown_hidden). Past fitting (areas added, an area opened out to its objects, the window lower) they hide, the areas' rows staying in place. Hidden by the builder (areas_alone), hidden however few. UI tests of big modules or areas with objects that look for the groups set Fit themselves.
