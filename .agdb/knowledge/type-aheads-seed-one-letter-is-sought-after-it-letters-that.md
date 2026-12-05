---
type: Gotcha
title: "type_ahead's seed: one letter is sought after it, letters that differ from it"
description: "How to seed dialog_view::type_ahead when no row is chosen, and which callers still seed it wrongly."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-05T10:23:46Z }
touches: [crates/mg-ui/src/widgets.rs, crates/mg-ui/src/dialog_view.rs]
asks:
  - Why does typing two letters in a list with nothing selected jump to the last row?
  - What should type_ahead be seeded with when no row is chosen?
  - Do list_keys and the outliner seed type_ahead the same way as dropdowns?
fingerprint: v2-63d36f68863a336c
created: 2026-12-05
author: augustaugur
---
dialog_view::type_ahead treats its 'at' two ways: one letter (or one letter repeated) goes to seek, which starts AFTER at; letters that differ start AT at. A caller with no row chosen must seed the last row for one letter and the first row for letters that differ, or the last row is tried first ('ab' over Abbey, Alpha, Abyss went to Abyss). widgets::typed_row (dropdowns) does this since review 5.16's WG2 follow-up. list_keys.rs (about line 174) and the outliner's list seeks (outliner.rs about lines 1304, 1461, 1595) still seed the last row for both: noted in the review, not changed there.
