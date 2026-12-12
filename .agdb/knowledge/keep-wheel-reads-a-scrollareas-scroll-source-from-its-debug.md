---
type: Gotcha
title: "keep_wheel reads a ScrollArea's scroll_source from its Debug text"
description: "egui 0.37 keeps ScrollArea::scroll_source private; mg_uikit::scrolling::keep_wheel_of reads mouse_wheel from the Debug text, and only where the wheel would be taken; a test pins it."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-12T08:09:33Z }
touches: ["crates/mg-uikit/src/scrolling.rs:keep_wheel_of", "crates/mg-uikit/src/controls.rs:show_rows_nested"]
asks:
  - why does keep_wheel format the ScrollArea with Debug
  - how do I know if an egui ScrollArea takes the mouse wheel
  - a disabled list swallows the wheel inside a form
  - after an egui upgrade a_list_without_the_wheel_passes_it_on fails
fingerprint: v2-6b94db1a35020220
created: 2026-12-12
author: August
---
A nested scroll keeps the leftover wheel (keep_wheel) so the scroll round it does not move at the list's end. A scroll that never takes the wheel (drawn in a disabled Ui, or ScrollSource without mouse_wheel) must pass it on. egui has no getter for scroll_source, so NestedScroll and mg_uikit::show_rows_nested clone the ScrollArea before show and keep_wheel_of checks format!("{area:?}") for "mouse_wheel: false". The format runs only when the pointer is over a scroll with more to show and there is a wheel delta this frame, never every frame. If an egui upgrade changes the Debug text, mg-uikit's a_list_without_the_wheel_passes_it_on fails; then look for a getter in the new egui. The plain keep_wheel(ui, out, axes) cannot know the scroll_source (no ScrollArea), so callers with one use keep_wheel_of. A disabled Ui is read with ui.is_enabled(): ScrollArea scrolls by the wheel only when its ui is enabled.
