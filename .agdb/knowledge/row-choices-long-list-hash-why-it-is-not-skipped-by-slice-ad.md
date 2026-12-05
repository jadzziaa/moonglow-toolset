---
type: Fact
title: "row_choice's long-list hash: why it is not skipped by slice address"
description: "widgets::choices_sig hashes every choice each frame while a long RowChoice list is open (0.17 ms of a 0.2 ms frame for 15,000 rows, test build). A (ptr, len) key is not sure, and the one sure cheap key (the GameData choice list's Arc held alive) needs every caller changed; review 5.16's WG3 left it."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-05T10:51:01Z }
touches: [crates/mg-ui/src/widgets.rs]
asks:
  - Why does an open long row_choice list hash all its choices every frame?
  - Can choices_sig be skipped when the slice pointer and length are unchanged?
  - "What would a sure cheap key for row_choice's kept list be?"
  - "How much does choices_sig cost per frame on a 15,000-row list?"
fingerprint: v2-23d0220b8d153ce1
created: 2026-12-05
author: augustaugur
---
Measured in review 5.16 (WG3) with a temporary kittest test (15,000 choices "Placeable Thing Name NNNNN", the list open, the pointer moving, test profile opt-level 1): `choices_sig` alone 170 us; a frame of the open list 204 us with it, 34 us with the call replaced by a constant. The reviewer proposed keeping `(choices.as_ptr(), choices.len(), sig)` and hashing again only when the pointer or length differ. Not sure: `RowChoice` takes `&[Choice]`, and a slice carries no identity: some callers make their list as they draw (gff_view's field without a game makes a new `Arc` of `plain_choices` each frame, for whichever meaning the field has), and the allocator may hand a new list the same address and length with other rows; a 2DA edited in place or a Reload Resources gives the same shape too. A stale order or filter result here shows wrong rows, which is worse than 0.17 ms. The sure cheap key would be the identity of `GameData::choice_list`'s `Arc<Vec<Choice>>` (its cache is cleared on every change, `mg-rules/src/lib.rs` choices.clear/retain), held alive in the kept state so its address is never reused; that needs a RowChoice API that takes the Arc and every long-list caller changed to pass it, so it was left as is.
