---
type: Fact
title: "List type-ahead seed of the last row with none chosen: unreachable through tree::typed_row"
description: "Why list_keys.rs, the Outliner's list seeks, tree::seek_in and the NUI layers list keep from.unwrap_or(len - 1) for letters that differ: tree::typed_row seeks letter by letter, so the second letter is sought from the row the first found, and every host keeps that row as its cursor. Settled by a probe in review 5.16 (fixer N)."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-05T10:51:01Z }
touches: [crates/mg-ui/src/list_keys.rs, crates/mg-ui/src/tree.rs, crates/mg-ui/src/outliner.rs]
asks:
  - "Do the list seeks that seed the last row with no row chosen send 'ab' to Abyss before Abbey?"
  - "Why was typed_row's none-chosen rule not shared with list_keys and the Outliner?"
  - "When can a list's type-ahead be sought with no cursor and letters that differ?"
fingerprint: v2-c18f2b73b2e5307c
created: 2026-12-05
author: augustaugur
---
`dialog_view::type_ahead` seeks letters that differ from its seed itself, so a seed of the last row tries the last row first. `widgets::typed_row` (dropdowns) passes the whole text typed at once, so it needed the none-chosen rule (first row for letters that differ). The list seeks that go through `tree::typed_row` (`list_keys.rs` ListKeys::begin, the Outliner's tileset, hak, factions, columns and bookmark lists, `tree::seek_in` for the module tree and the Outliner's rows, `nui_view/panels.rs`, `table_view/panels.rs`) do not: `typed_row` loops over the letters and calls `seek(to.or(cursor), typed)`, so after the first letter finds a row (a single letter, seeded at the last row, finds the first row beginning with it), the next letters are sought from that row. The only way to reach "letters that differ, from None" is a host that leaves its cursor unset on the frame after the first letter while the typed text is still live (within `TYPE_AHEAD`). A probe in review 5.16 (kittest harness on ListKeys::begin, names Abbey, Alpha, Abyss) passed for "ab" in one event and in two frames with a host that keeps `keys.to()`, and failed only with a host that drops it. Every host checked keeps it: the ListKeys hosts apply `keys.to()`, CheckKeys keeps it in `id.with("cursor")`, the trees through `tree_keys`/`tree_at`, the Outliner lists store `marks_cursor`/`cursor`, and Escape in the module tree and the Outliner hands the keys away (`give_arrows`), so the next letter does not reach that list. So no fix was made. If a host is ever added that does not keep the row, route the seeds through one helper with typed_row's rule.
