---
type: Gotcha
title: A context menu taller than its window is cut off at the bottom and does not scroll
description: "Why a UI test's pointer click on a low row of a right-click menu does nothing in the least window, and how to click it."
tags: []
status: stable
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
egui's context menus have no scroll area: one taller than the window is put at the top edge and runs off the bottom (the area view's ground menu is about 390 points tall; LEAST_WINDOW_SIZE is 320). The wheel moves nothing. popup_item still finds the off-window rows, and egui_kittest's click() is a pointer click at the row's middle, so it silently misses and closes the menu. Where the row's middle is outside ctx.content_rect(), use click_accesskit() (openers_world.rs, Show Another Tile). A builder cannot reach those rows with the pointer at that size; an application fix (a scrolling menu) was not made.
