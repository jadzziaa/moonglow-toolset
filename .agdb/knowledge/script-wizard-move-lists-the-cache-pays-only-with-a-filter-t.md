---
type: Decision
title: "Script wizard move lists: the cache pays only with a filter typed"
description: "Why CachedMoveLists in script_wizard.rs stays though it hashes every row each frame (review 5.16 SC5, measured)."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-05T08:48:00Z }
touches: [crates/mg-ui/src/script_wizard.rs]
asks:
  - Why does script_wizard keep CachedMoveLists when it hashes every row each frame?
  - "Can the script wizard's move lists be built directly each frame?"
  - What did review 5.16 SC5 measure?
fingerprint: v2-82eeb89b380d49fc
created: 2026-12-05
author: augustaugur
---
Review 5.16 SC5 proposed deleting CachedMoveLists (script_wizard.rs, move_lists) and building the two lists directly each frame. Measured on 3,000 rows (a temporary test, not committed): with no filter, cached 35 us against direct 31 us a frame; with a filter typed, cached 33 us against direct 564 us, because the direct form folds every name (Needle::finds) each frame. The cache stays; the D9 test move_lists_follow_the_rows_not_their_count holds its key to the rows, not their count.
