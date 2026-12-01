---
type: Decision
title: "The Areas list dragged to the pane's foot"
description: "How the Areas well's line goes past the fitted height to the pane's foot, where the groups hide, without 5.7.0's two scroll bars (tree::under_the_well)."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-01T23:07:35Z }
verified:
  - { by: agdb/0.2.0, at: 2026-12-01T23:14:28Z }
touches: ["crates/mg-ui/src/tree.rs:under_the_well", "crates/mg-ui/src/tree.rs:well_handle", "crates/mg-ui/src/tree.rs:areas_well"]
asks:
  - why do the groups under a tall Areas well scroll by themselves
  - how does dragging the Areas line to the foot hide the groups
  - why does the Filter not move the Areas line or show hidden groups
  - "what did 5.8.0's cap on the Areas well protect"
fingerprint: v2-5988a43021bfdc5e
created: 2026-12-01
author: augustaugur
---
Owner's ruling of 2026-12-01 on El Grillo's report: 'Area list should be draggable to the bottom of the pane, where it will auto hide as if the grip was double clicked.' 5.8.0's cap kept off 5.7.0's fault: the well past the tree's view, its scroll bar beside the tree's, the groups only at the end of the tree's scroll. Now Rows(n) over the fitted rows is 'tall' (tree_rows): Areas is laid out, then the other groups in under_the_well, a ScrollArea from the well's foot to the tree's foot, so the tree never scrolls. Its child ui takes the tree's scope_id: TreeGroup's open states are make_persistent_id, keyed by scope, else a group open in one layout is closed in the other. Tall is decided by all the areas' height as last laid out unfiltered (well_content, a temp by module), so the Filter leaves the line. Over well_most (WELL_SNAP_ROWS short of the foot) the drag sets areas_alone and puts areas_height back to what it was at the press: the double click restores it. Pressed on the bar, the drag starts at well_room rows. Opened out (Open) the line is still not dragged (ruling of 2026-11-30). areas_alone no longer depends on the Filter; what was typed while hidden opens the groups when they are shown (tree-typed-hidden).
