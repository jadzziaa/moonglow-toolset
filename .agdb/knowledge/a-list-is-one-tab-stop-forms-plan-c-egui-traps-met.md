---
type: Gotcha
title: "A list is one Tab stop (forms plan C): egui traps met"
description: "How every wizard and form list became one Tab stop with the arrows inside, and the egui traps that broke tests on the way."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-02T22:35:45Z }
touches: [crates/mg-ui/src/list_keys.rs, "crates/mg-uikit/src/controls.rs:list_row", "crates/mg-ui/src/widgets.rs:tab_round_the_dialog", "crates/mg-ui/src/blueprint/inventory.rs:item_list"]
asks:
  - why is every row of a list a Tab stop
  - Shift+F10 opens a popup that closes at once
  - how does Tab stay inside a wizard
  - Ctrl+C over an inventory stopped working
fingerprint: v2-c34f5a4a38b8d6e2
created: 2026-12-02
author: augustaugur
---
## Decided (owner's rulings for C, 2026-12-02)
- A list is ONE focusable widget (`ListKeys::end`, `Sense::focusable_noninteractive`, Role::List, ringed); its rows are `mg_uikit::list_row` / `list_row_drag` / `list_keys::grid_row`, sensed `Sense::CLICK` (| `DRAG`). Lists of check boxes: `CheckKeys` (Space acts at the cursor), checkboxes `.tab_stop(false)`. Trees: `ListKeys::tree`, `branch_row`, `tree_keys`. Multi-select: `ListKeys::many` (Ctrl+arrows; Shift via the host's modifiers).
- A picture grid or a page rail keeps only the chosen cell a stop (`click()` for it, `CLICK` for the rest), the segmented control's pattern; `grid_arrow_pick` + a refocus temp moves it.
- Row buttons (Remove, Infinite, Equip) are no stops: Delete, Space, Shift+F10 on the list.
- Tab stays in the dialog on top: `widgets::tab_round_the_dialog` (end of `dialogs_end`).

## Watch out
- egui 0.37: `Sense::click()` AND `Sense::drag()` include FOCUSABLE. A drag-only grip is a stop too.
- `Popup::context_menu(&r).open_memory(None)` OVERRIDES its own right-click opening: call `open_memory` only when the key opened it.
- A popup opened by a key has no pointer for `context_menu`'s `at_pointer_fixed`: it opens and closes the next frame. Keep its `at_position` in temp data while open (as `row_copy::row_menu_saying` does).
- Guards like `memory.focused().is_none()` (clipboard keys over a list) break once a click gives the list focus: add `|| list_keys::has_keyboard(ctx)`.
- Full-width rows fill a list laid out wider than its column (`set_min_width(260)`, `part_width`): `form_columns`/`properties_panel` tests then flag it; cap with `available_width()`.
- With nothing focused, egui gives Tab to the first stop of all (the menu bar), even under a modal wizard: `tab_round_the_dialog` requests the dialog's first stop then (Shift+Tab its last). Tab from the last stop wraps via `set_modal_layer` (next frame); Shift+Tab from the first via `wrap_back` (egui's Previous focuses `last_interested` next frame).
- The wrap applies to whatever dialog is on top in `Dialogs::open` (tool windows too), not only modal wizards.
- `ScrollArea::show(..).inner_rect` can be wider than the frame drawn round the rows: ring the frame's rect (Area Wizard tilesets).
- `commands.rs` marks a focused widget that got Delete as a text field (`text_typed`), and Ctrl+Z then skips the module's Undo: a list with the keyboard is excluded through `list_keys::has_keyboard` (a list of its own making calls `list_keys::mark_keyboard`, as the haks in use do).
- A click handler that calls `request_focus` on the list's id BEFORE the list's widget is made loses it (egui takes focus from a widget clicked beside): give it after the `interact`, as `ListKeys::end` does.
