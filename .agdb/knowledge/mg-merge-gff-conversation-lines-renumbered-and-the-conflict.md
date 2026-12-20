---
type: Decision
title: "mg merge-gff: conversation lines renumbered, and the conflict file"
description: "How mg merge-gff checks the identity of lines, numbers additions and writes a NAME.conflicts edit file for mg apply."
tags: []
status: stable
generated: { by: codex/gpt-6.3-astra, at: 2026-12-19T09:40:45Z }
touches: [crates/mg-module/src/merge.rs, crates/mg-edit/src/diff.rs, apps/mg/src/merge.rs, crates/mg-gff/src/merge.rs, crates/mg-schema/src/merge.rs, crates/mg-edit/src/wire.rs]
asks:
  - How does mg merge-gff merge two builders adding nodes to one dlg conversation?
  - Why does a conversation merge give a /(lines) conflict?
  - "What is the .conflicts file mg merge-gff writes beside a file, and how are its edits ordered?"
  - How do I take one side per conflict after a failed GFF merge?
fingerprint: v3-92310c4ba944fd0a.7a5ff999739742f4/69fa8ec1a82481b4/4b5dc77d1a608830.9c50a0520379bc20/2b49ceaa91189742/344e43d90ab96c8f.b617da946d04a399/b4ef7f81bbe45612/6f4751e20b97e5d3.e3b4e9f75d1f6f50/afdcccf4ed30e6b6/cd1726cc958acaaf.3f204358f1f07b5d/f662d9ee1535a5d4/340232fee8670c45.1e09ffe256cd1469/e48c42928ba1b7f5/005fe9db12057507
created: 2026-11-26
author: augustaugur
---
## Decided
- **Conversations** (`mg_module::merge`, not mg-schema: it needs `dialog::renumber`, and mg-schema depends only on mg-core/mg-gff). Lines (`EntryList`, `ReplyList`) merge by place, so theirs is rebased first: where both sides added lines of a kind (and not the same ones), theirs' new lines go after ours' (ours' new ones copied into theirs' list at their numbers, so the by-place merge sees them on both sides), every link of theirs with `Index >= base count` shifted by ours' added count (`StartingList` and `EntriesList` point at entries, `RepliesList` at replies; `IsChild` links too), and a struct id that was its place moves with it. New lines both sides begin with the same (a cherry-pick) are taken as one: the shift starts after the leading equal new lines. mg-schema's rules key link lists by target: `StartingList` by `Index` (its links have no `IsChild`), `RepliesList`/`EntriesList` by `Index`+`IsChild`, so both sides' links appended to one line both stay.
- **Guard** (merge/align.rs). Both sides changed the lines differently: require each original line to be identifiable by exact localized text and speaker under its owner, even at unchanged numbers. Only pure Text edits with all other line fields and links unchanged can use their positions without exact matches. Reject twins or keys that changed slots in this case. Retry a proven renumbering only with canonical storage. Otherwise use one `/(lines)` conflict at 0, taking lines and links whole.
- `NumWords` both changed: O + T - B. When both sides are as Aurora writes them (`dialog::renumber` leaves them unchanged), the merge gets `dialog::renumber` (ids by place, word count recounted).
- **Conflict file**: on an unsettled conflict, `%A` stays raw ours and exit 1, and `NAME.conflicts` is written beside `--path` (else OURS; resource name from the file name minus `.json`/`.nwnt`, else stem + GFF type). Not `.json`: nasher's `src/**/*.{nss,json}` would take it. Contents: an `mg apply` edit file, first `gff_edits(ours -> merge with ours' side of all)` (theirs' clean changes, must be kept), then per conflict k `gff_edits(M_ours -> merge_choosing(k theirs, rest ours))`, groups sorted by first edit's place descending (ties: later conflict first) so any subset applies. Groups whose edits overlap (one inserts/removes items of a list over a stretch the other edits within, by doubled places: item i = 2i, insert before i = 2i-1; e.g. an `(order)` conflict and a value in that list) are joined and their edits recomputed for both (`overlap` in apps/mg/src/merge.rs); field edits on one item, or inserts at one place, don't join. 286 conflicts in a 2,000-object area: 0.8 s. Each edit has a `note` (wire.rs now reads past `note`, `mg_edit::wire::NOTE`); the JSON maps each conflict to its edit indices (`conflicts[i].edits`).
- `mg_gff::merge::merge_choosing(.., choose: &dyn Fn(usize) -> Prefer, ..)`: conflicts are numbered in discovery order, which doesn't depend on the choices.
- `mg_edit::diff::gff_edits`: struct fields set/removed/appended (field order not kept); lists: common prefix/suffix, LCS of the middle (capped at 1M pairs), gaps of equal length edited in place, others removed and inserted; edits go last place first. A struct id change or duplicate labels: the item replaced (remove + insert), a struct field set whole, the root: `SetResource`.

## Watch out
- Saves in Aurora, repeated merges and rebases can change the numbering. See “Repeated conversation merges use exact sibling identity after renumbering” for the strict retry, its word-count guard and the effect on --prefer.
- Deleting and replacing the last line can resemble a text edit. Never combine that uncertain identity with a change to a script, condition, child or other link by position.
- Tests: `crates/mg-module/src/merge.rs` (oracle: ours with theirs' additions replayed by `add_node`), `apps/mg/tests/merge_gff.rs` (every subset of three conflicts through `mg apply`; the git driver on a nasher project needs `[target.sources] include` in nasher.cfg or `mg apply` finds no resource).
