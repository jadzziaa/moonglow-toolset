---
type: Decision
title: Repeated conversation merges use exact sibling identity after renumbering
description: "How the driver avoids misplaced scripts, comments and links even with unchanged line counts and why some rebases still conflict."
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-19T06:48:31Z }
touches: [crates/mg-module/src/merge/align.rs, crates/mg-module/src/merge.rs, apps/mg/tests/merge_gff.rs]
asks:
  - Why did the second merge of conversation additions fail?
  - How does a conversation merge prove the identity of a renumbered reply?
  - When does --prefer ours keep their new lines?
  - Why check NumWords before aligning conversations?
fingerprint: v3-3a09d4cb49143ee9.34726b46d7977e56/9202640fda004b87/366c0e38cb76303b.f515fd41313c006f/9e16c3bfc6e1bdbb/8ab9d19853864771.cf499f8c5e072ce0/6e270a73a2a0c8de/6724dfb6df944e97
created: 2026-12-19
author: August
---
The first merge puts their new replies after ours. The next common base can hold those same replies at different indices. Neither unchanged counts nor Renumbering::by_lines prove unchanged numbers. A rewritten greeting changes all descendant signatures. Treating None as a text edit put a script intended for B1 on A1 after a second merge. The bookmark matcher can also pair twin replies by order. A missing bookmark match is never evidence for a merge.

For ordinary merges prove the original keys unique at their original slots. Only when both graphs differ from the base solely in Text at fixed slots can the driver merge text by position. Reject sibling twins and keys changing slots even then. A shared leading addition also needs the same owner and shared targets. Two identical new replies under different owners need separate slots. For a retry at different indices require canonical IDs and NumWords for all three files. Talk-table words may not be in the embedded text, so recounting arbitrary files can lose information.

Walk owning links from the starts. Match each original under its matched parent by the entire localized string and raw speaker, exactly once. On a retry reject missing or ambiguous originals, identical additions on both sides under that parent, malformed graphs and ambiguous links. A removed child list opposite an addition can lose the owning link. A remove-versus-edit choice amid two reorderings can shift conflict numbers. Keep these as /(lines).

Keep our indices. Fill our additions into working base and theirs, append their additions and translate every Index, including links to lines owned elsewhere. Normalize positional IDs for comparison and renumber after the schema merge. Storage order and reply order differ. Even --prefer ours keeps both additions on success. Only known links can be retargeted. Test both Git orders, reverse merge, rebase and conflict edit subsets in merge_gff.rs.
