---
type: Gotcha
title: A context menu taller than its window is cut off at the bottom and does not scroll
description: "Why a UI test's pointer click on a low row of a right-click menu does nothing in the least window, and why a right click there selects the start location."
tags: []
status: deprecated
generated: { by: agdb/0.2.0, at: 2026-12-08T22:34:16Z }
touches: [crates/mg-ui/tests/app/dialog_pattern/openers_world.rs, "crates/mg-uikit/src/menu.rs:context_menu"]
asks:
  - Why does a dialog not open in the 420 by 320 window after clicking a menu row?
  - Does a long context menu scroll when the window is too short for it?
  - How do I click a menu row that is below the bottom of the test window?
fingerprint: v2-b74b8806945ce03a
created: 2026-12-08
author: augustaugur
---
egui's context menus have no scroll area: one taller than the window is put at the top edge and runs off the bottom (LEAST_WINDOW_SIZE is 420 by 320; the area view's menu of a placed object is taller). The wheel moves nothing. popup_item still finds the off-window rows, and egui_kittest's click() is a pointer click at the row's middle, so it silently misses and closes the menu; click_accesskit() reaches such a row. A builder cannot reach it with the pointer at that size; an application fix (a scrolling menu) was not made.

The ground menu with nothing selected just fits (its last row ends at 315 of 320). In that window the area view is a strip and a 40 m area about 30 points wide, so a right click near the middle is within reach of the start location's marker (RING_REACH, 11.5 points) and selects it; openers_world.rs (Show Another Tile) clicks near a corner.
