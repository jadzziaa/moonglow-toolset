---
type: Gotcha
title: The Backpack wheel can stop with the last item clipped
description: "How to distinguish a real inventory row clipped by its column from a paint artifact, and how to reproduce the wheel trap."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-13T01:51:01Z }
touches: ["crates/mg-ui/src/blueprint/inventory.rs:item_list", crates/mg-ui/tests/screens.rs]
asks:
  - Why does the Backpack stop scrolling under two potions?
  - How do I reproduce the clipped last inventory row?
  - When should the inventory pass wheel input to its column?
fingerprint: v2-2ca113b0f2e899fa
created: 2026-12-13
author: August
---
The item list has a minimum height inside a scrollable column. In a short view, the column can clip the list even when the list's own scrollbar has reached the end. The usual show_nested wrapper consumes the remaining wheel input. Scrolling over the header bypasses it and misses the bug.

Run the ignored backpack_scroll picture with the wheel over the potions. A torch follows them. At the list's limit, let the enclosing column use the remaining wheel only toward a clipped edge. Keep the wheel inside a fully visible long list as before. The short-column test uses real item rows for creatures, stores and placeables without a game install.
