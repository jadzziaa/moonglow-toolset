---
type: Decision
title: Repeated conversation merges use exact sibling identity after renumbering
description: Why mg merge-gff can combine some second merges and rebases while retaining /(lines) for ambiguous or noncanonical conversations.
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-19T04:56:22Z }
touches: [crates/mg-module/src/merge/align.rs, crates/mg-module/src/merge.rs, apps/mg/tests/merge_gff.rs]
asks:
  - Why did the second merge of conversation additions fail?
  - How does a conversation merge prove the identity of a renumbered reply?
  - When does --prefer ours keep their new lines?
  - Why check NumWords before aligning conversations?
fingerprint: v3-3a09d4cb49143ee9.8c8364814407699c/21f06449e4b33299/dc31da1033f4663c.da0b5fc83d2813a2/4244e78de3fb1d81/6dced55731074a1f.b762637f5422c818/5042a9dd5ab5661c/ade45a3204f916d5
created: 2026-12-19
author: August
---
The first merge puts their new replies after ours. The next common base can hold those same replies at different indices. This changes the old blanket rule for /(lines) only when the ordinary in-place path fails. Do not use the bookmark matcher as proof. It can guess by position. Require canonical IDs and NumWords for all three files. Talk-table words may not be in the embedded text, so recounting arbitrary files can lose information.

Walk owning links from the starts. Match each original under its matched parent by the entire localized string and raw speaker, exactly once. Reject missing or ambiguous originals, identical additions on both sides under that parent, malformed graphs and ambiguous links. A removed child list opposite an addition can lose the owning link. A remove-versus-edit choice amid two reorderings can shift conflict numbers. Keep these as /(lines).

Keep our indices. Fill our additions into working base and theirs, append their additions and translate every Index, including links to lines owned elsewhere. Normalize positional IDs for comparison and renumber after the schema merge. Storage order and reply order differ. Even --prefer ours keeps both additions on success. Only known links can be retargeted. Test both Git orders, reverse merge, rebase and conflict edit subsets in merge_gff.rs.
