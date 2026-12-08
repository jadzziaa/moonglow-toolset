---
type: Gotcha
title: "A picture grid's focus is not a field's: area keys use keyboard_taken"
description: "Why WASD and the area's letter keys stopped after a click on a Gallery picture (BR88), and how the area view tells a grid's focus from a field's."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-08T14:26:47Z }
touches: ["crates/mg-ui/src/area_view.rs:keyboard_taken", "crates/mg-uikit/src/gallery.rs:grid_has_focus"]
asks:
  - Why did WASD stop working after clicking a tile picture?
  - "How does the area view tell a field's focus from a picture grid's?"
  - Which keys does a focused gallery grid keep?
  - Where should a new area-view key check for typing?
fingerprint: v2-f3b00d585f9e3ec6
created: 2026-12-08
author: augustaugur
---
A click on a GalleryGrid picture gives the grid egui focus (its arrows choose pictures). The area view checked memory.focused().is_some() as 'typing', so the camera keys, tool keys (R, B, M, F10), turning keys, and copy and paste all did nothing (BR88, 2026-12-08). Fix: area_view::keyboard_taken = focused && !mg_uikit::gallery::grid_has_focus (the grid records its id and pass while focused). The arrows stay the grid's (Taken.arrows = grid || has_arrows). Page Up and Page Down (the door hook's step) still yield to any focus, since the grid uses them. A new area-view key that should not fire while typing uses keyboard_taken, not focused().is_some().
