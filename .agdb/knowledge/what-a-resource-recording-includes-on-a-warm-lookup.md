---
type: How-to
title: What a resource recording includes on a warm lookup
description: "How to distinguish dependencies on layers, strings and the language from data kept by a caller."
tags: []
status: stable
generated: { by: codex/gpt-6.3-astra, at: 2026-12-19T06:07:40Z }
touches: [crates/mg-resman/src/record.rs, "crates/mg-rules/src/lib.rs:GameData::record", "crates/mg-module/src/lights.rs:plan"]
asks:
  - Why can a warm lookup need a recording of the layers it skipped?
  - How do I count resource reads per frame in a UI test?
  - Does GameData record a string read when its table is already in memory?
  - Why are there extra reads during a recorded Verify?
supersedes: [counting-resource-reads-per-frame-with-gamedata-record]
fingerprint: v3-ab338e92cf75c166.2c841e93a5177acf.922c81a59f8d7a2a/d01d81bb1b5f2847/b3c33f3d3356bc01.5ea4ed8f559ce110
created: 2026-12-19
author: august
---
Settle the view, let it draw once, then record one more frame. Finish the recording and filter by resource type. Repeated reads from one source coalesce. Recording 50 frames together undercounts per-frame work. In the creature Advanced page test, the count for ten worn items fell from ten UTI reads to zero after the calculated challenge rating was kept. Shared lists and Verify can do more work during a recording to account for dependencies hidden in their caches. Do timing measurements separately.

A hit includes the names above the chosen layer. Use copies, keys_where or listed_layers when lower or absent layers also affect the answer. For example, removing a lower hak can change a lights refusal without changing the winning placeables.2da. keys_where records even a search that found no matching layers. Use the layer index for a particular copy. Two layers can have the same label.

GameData notes a loaded talk table by its contents, including the language, text, sounds and float bits. The first recorded read computes the hash. Replacing or editing the table invalidates it. A choice of embedded text needs only language.txt. The encoding lookup notes its inputs even when kept. Include caller arguments, module edits, files opened outside ResMan and values already kept in the view in any result key that needs them. A recording cannot discover those inputs.
