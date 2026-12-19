---
type: Decision
title: "mg merge-gff: conversation lines renumbered, and the conflict file"
description: "How mg merge-gff numbers new lines, retries after renumbering and writes a NAME.conflicts edit file for mg apply."
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-19T04:57:05Z }
touches: [crates/mg-module/src/merge.rs, crates/mg-edit/src/diff.rs, apps/mg/src/merge.rs, crates/mg-gff/src/merge.rs, crates/mg-schema/src/merge.rs, crates/mg-edit/src/wire.rs]
asks:
  - How does mg merge-gff merge two builders adding nodes to one dlg conversation?
  - Why does a conversation merge give a /(lines) conflict?
  - "What is the .conflicts file mg merge-gff writes beside a file, and how are its edits ordered?"
  - How do I take one side per conflict after a failed GFF merge?
fingerprint: v3-92310c4ba944fd0a.7a5ff999739742f4/94de5e7803bbbb5f/447dd252916852cd.9c50a0520379bc20/2b49ceaa91189742/344e43d90ab96c8f.b617da946d04a399/b4ef7f81bbe45612/6f4751e20b97e5d3.e3b4e9f75d1f6f50/afdcccf4ed30e6b6/cd1726cc958acaaf.da0b5fc83d2813a2/4244e78de3fb1d81/6dced55731074a1f.1e09ffe256cd1469/e48c42928ba1b7f5/005fe9db12057507
created: 2026-11-26
author: augustaugur
---
## Decided
- **Conversations** (`mg_module::merge`, not mg-schema: it needs `dialog::Renumbering::by_lines` and `dialog::renumber`, and mg-schema depends only on mg-core/mg-gff). Lines (`EntryList`, `ReplyList`) merge by place, so theirs is rebased first: where both sides added lines of a kind (and not the same ones), theirs' new lines go after ours' (ours' new ones copied into theirs' list at their numbers, so the by-place merge sees them on both sides), every link of theirs with `Index >= base count` shifted by ours' added count (`StartingList` and `EntriesList` point at entries, `RepliesList` at replies; `IsChild` links too), and a struct id that was its place moves with it. New lines both sides begin with the same (a cherry-pick) are taken as one: the shift starts after the leading equal new lines. mg-schema's rules key link lists by target: `StartingList` by `Index` (its links have no `IsChild`), `RepliesList`/`EntriesList` by `Index`+`IsChild`, so both sides' links appended to one line both stay.
- **Guard** (`in_place`): a side keeps the base's numbering only if it has at least as many lines of each kind, every owning link of the base (`IsChild` 0, and starting links) is still there at each base line (multiset), and `Renumbering::by_lines(base, side)` finds no base line at another number (`Some(j)`, j != i; `None` is fine: a text edit). When that fails while both sides changed lines differently, try exact sibling alignment (merge/align.rs). If that too fails, keep one conflict `/(lines)` (`mg_module::merge::LINES_CONFLICT`), number 0, taking one side's three lists whole (per-list conflicts let `--prefer theirs` pair one side's lines with the other's links). Moonglow's `move_link` trips it too (safe direction).
- `NumWords` both changed: O + T - B. When both sides are as Aurora writes them (`dialog::renumber` leaves them unchanged), the merge gets `dialog::renumber` (ids by place, word count recounted).
- **Conflict file**: on an unsettled conflict, `%A` stays raw ours and exit 1, and `NAME.conflicts` is written beside `--path` (else OURS; resource name from the file name minus `.json`/`.nwnt`, else stem + GFF type). Not `.json`: nasher's `src/**/*.{nss,json}` would take it. Contents: an `mg apply` edit file, first `gff_edits(ours -> merge with ours' side of all)` (theirs' clean changes, must be kept), then per conflict k `gff_edits(M_ours -> merge_choosing(k theirs, rest ours))`, groups sorted by first edit's place descending (ties: later conflict first) so any subset applies. Groups whose edits overlap (one inserts/removes items of a list over a stretch the other edits within, by doubled places: item i = 2i, insert before i = 2i-1; e.g. an `(order)` conflict and a value in that list) are joined and their edits recomputed for both (`overlap` in apps/mg/src/merge.rs); field edits on one item, or inserts at one place, don't join. 286 conflicts in a 2,000-object area: 0.8 s. Each edit has a `note` (wire.rs now reads past `note`, `mg_edit::wire::NOTE`); the JSON maps each conflict to its edit indices (`conflicts[i].edits`).
- `mg_gff::merge::merge_choosing(.., choose: &dyn Fn(usize) -> Prefer, ..)`: conflicts are numbered in discovery order, which doesn't depend on the choices.
- `mg_edit::diff::gff_edits`: struct fields set/removed/appended (field order not kept); lists: common prefix/suffix, LCS of the middle (capped at 1M pairs), gaps of equal length edited in place, others removed and inserted; edits go last place first. A struct id change or duplicate labels: the item replaced (remove + insert), a struct field set whole, the root: `SetResource`.

## Watch out
- Saves in Aurora, repeated merges and rebases can change the numbering. See “Repeated conversation merges use exact sibling identity after renumbering” for the strict retry, its word-count guard and the effect on --prefer.
- What the guard can't see: the last line deleted and another added under the same parent at the same place (indistinguishable from editing it).
- Tests: `crates/mg-module/src/merge.rs` (oracle: ours with theirs' additions replayed by `add_node`), `apps/mg/tests/merge_gff.rs` (every subset of three conflicts through `mg apply`; the git driver on a nasher project needs `[target.sources] include` in nasher.cfg or `mg apply` finds no resource).
