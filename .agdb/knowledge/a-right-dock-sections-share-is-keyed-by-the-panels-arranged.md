---
type: Gotcha
title: "A Right Dock section's share is keyed by the panels arranged in it, not shown; the Areas well caps at fitted"
description: "Why Right Dock sections jumped in height on select/clear in 5.7.0, and why the Areas well's grip stops at the fitted height."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-29T08:01:06Z }
verified:
  - { by: agdb/0.2.0, at: 2026-12-01T23:14:28Z }
touches: ["crates/mg-ui/src/shell.rs:arranged", "crates/mg-ui/src/tree.rs:well_handle"]
asks:
  - Why does a Right Dock section change height when the selection changes?
  - "How is a stacked section's share chosen in shell.rs?"
  - Why did the Areas well show two scroll bars?
  - "Why can't the Areas grip be dragged past the fitted height?"
fingerprint: v2-cb3435ac5ed543fd
created: 2026-11-29
author: augustaugur
---
2026-12-01: the cap at the fitted height is gone (the owner's ruling: the list is dragged to the pane's foot). What it was for, no two scroll bars beside each other, is kept otherwise: see "The Areas list dragged to the pane's foot".

5.7.0 owner report: in a custom arrangement [[Palette],[Preview,Properties]] at 3440x1440 the seam jumped about 60 pt on select/clear. Wide windows hide Properties while nothing editable is selected; Stack::share looked up section_share_index by the panels shown, so [Preview] alone took index 2 (the Preview-alone share) and [Preview,Properties] index 1. Fix: shell::arranged maps a shown section back to the section arranged in active_area_right_base (its first panel's stack().find), used in Stack::share and section_seams. Test: properties_panel::the_seam_over_preview_and_properties_stays_as_the_selection_changes (833 against 774 unfixed). Same report: the Areas well's Rows(n) was capped by the area count, not the room, so it grew past the tree's view (two scroll bars, the groups under it scrolled off, also with the Outliner folded). Now capped at the fitted height (tree::areas_well, well_handle); drag-to-open-out removed, Open Out from the menu is the one-list choice. A panel too short for the fitted well keeps the least five rows and the tree scrolls (the board's rule, held by module_panel.rs tests: laying the areas out there, tried, put 113 rows between the filter and the groups in the least window).
