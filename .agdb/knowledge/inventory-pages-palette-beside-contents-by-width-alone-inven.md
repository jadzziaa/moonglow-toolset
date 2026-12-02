---
type: Decision
title: "Inventory pages: palette beside contents by width alone (inventory_columns)"
description: "How the Inventory pages lay out their palette and contents side by side and stacked (owner's rulings of 2 December 2026), and the traps met testing it."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-02T22:18:12Z }
touches: ["crates/mg-ui/src/blueprint/inventory.rs:palette_columns", crates/mg-ui/tests/app/inventory_layout.rs]
asks:
  - Why does the store or chest inventory stack the palette over the contents?
  - Where is the width at which an Inventory page stacks?
  - "Why does widgets::two_columns not suit the inventory?"
  - Why does min_scrolled_height do nothing in the inventory columns?
fingerprint: v2-845b71b84596a2e3
created: 2026-12-02
author: augustaugur
---
## Decided
- `blueprint::inventory::inventory_columns` (and `palette_columns`, which an encounter's Creature List also uses at 280 + 440) stands the palette (260) beside the contents (at least 320, gap 16) where the page is at least 596 wide (STACKS_UNDER, the owner's "inventory stacks under 596"), never in a narrow form or the Properties panel. Below that it stacks, the tree capped at 0.4 of the view (`stacked_tree`, read by `item_picker` and `palette_picker_over`).
- Side by side, each column is `columns_height`: the form scroll's view less the page bar and margin and a 48 strip (COLUMN_STRIP), so the next page's bar stays in sight and the wheel over it scrolls the pages (B keeps the wheel inside a list).
- The store and chest lists reach to the column's foot through `column_foot` (ui.data, set only while add(ui, 1) runs, removed after: context-wide temp data must not leak into nested scrolls). The creature and edit-together contents go in a ScrollArea of their own.
- `widgets::two_columns` stays for its other users. Its memory of widths drawn kept the store stacked at a width that fits, which is why the inventory left it.

## Watch out
- The columns are `ui.new_child` with a bounded max_rect, so `min_scrolled_height` on their scrolls changes nothing (mutating it to 64 kept the tests green). What the tests hold is the column height: the next page's bar must stand just under the columns (`next_page_in_view`).
- An edit-together window floats in the default test mode and, once narrowed, does not widen with the screen. `several_together_stand_side_by_side` reopens it as a tab to test by width.
- show_rows lays out one row past the list's foot, out of sight. `a_long_store_page_lays_out_the_rows_in_sight` wheels on to the list's end before clicking the last row.
- The palette's segmented buttons are named "Standard Palette" and "Custom Palette", not "Standard".
