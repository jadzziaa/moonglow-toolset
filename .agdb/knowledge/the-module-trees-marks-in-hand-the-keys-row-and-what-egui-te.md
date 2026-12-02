---
type: Gotcha
title: "The module tree's marks: in hand, the keys' row, and what egui tells tests"
description: "Why a closed area's row stayed marked (GitHub 57), the two marks a tree row can have, and how a test reads a row's mark (accesskit toggled, not selected)."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-02T12:05:05Z }
touches: ["crates/mg-ui/src/tree.rs:follow_front_tab", crates/mg-ui/tests/app/tree.rs]
asks:
  - Why does an area stay highlighted in the module tree after its tab is closed?
  - Why are two rows of the module tree marked at once?
  - How does a UI test tell which mg_uikit TreeRow is marked?
  - Where is tree_marked cleared?
fingerprint: v2-8ae9cacd43340e00
created: 2026-12-02
author: augustaugur
---
A module tree row is drawn marked for three reasons (tree.rs, marked = in_hand || at_row || chosen): the row in hand (Moonglow::tree_marked, the resource of the tab last chosen, or with Show the Tab Chosen off the area in front), the row the keys are at (tree_cursor, moved by a click on a row), and rows chosen together (more than one). Before 5.13 tree_marked was cleared only when a module opened (lib.rs), so a closed tab's row stayed marked and a row clicked after it made two (GitHub issue 57, AvlisBuddha). follow_front_tab now clears it when a tab closes and no open tab's tree_keys (or Module Properties, for module_row) holds it. The keys' row marked beside an open tab's row is by design and stays. In tests: mg_uikit::TreeRow reports its mark through WidgetInfo::selected, which egui 0.37 turns into accesskit toggled (Toggled::True), not is_selected(): query n.toggled() under the 'Module Tree Rows' node (the_tree_mark_goes_with_the_tab_closed). The Scripts group's row is labeled 'Scripts (N)'.
