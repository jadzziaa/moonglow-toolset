---
type: Decision
title: Filter placed objects in the active area
description: How the Outliner keeps its search independent of the module tree and limits list commands to selected matches.
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-29T00:22:01Z }
touches: ["crates/mg-ui/src/tree.rs:AreaNames::outliner_matches", "crates/mg-ui/src/outliner.rs:Outliner::chosen_rows", "crates/mg-ui/src/outliner.rs:panel"]
asks:
  - How do I search a long list of placed creatures or waypoints in one area?
  - Why does the Outliner keep separate matching groups from the module tree?
  - Can deleting a filtered Outliner row also delete selected objects outside the filter?
fingerprint: v3-74b332965f362881.73beaa9998cb8403.f978fdabba88e69a.2d644152ef030baf
created: 2026-12-29
author: august
---
The module tree searches a module. The area Outliner searches only the active area's placed objects. The text belongs to the area. Both use the original GIT indices in the tree's sorted orders, with one folded name and tag per row. AreaNames::read_again invalidates the cached results when an edit or Undo changes the area. Keep the distinction between an inactive filter (all rows) and one with no matches (an empty list).

The Outliner opens matching kinds once when the text changes. Search folds and the scroll position stay separate from the unfiltered list. Selection in the view stays intact. Multi-object commands from the filtered list use only selected matches. Using the entire selection for Delete removed a second object hidden by the filter. The Outliner tests select an object deep in the original list, filter it out, add another, then check which object Delete and Undo affect.

A heading or empty list owns Delete even with the pointer over the area. After deleting several matches, return the keyboard cursor to the kind so a second press cannot delete another row at a shifted index.
