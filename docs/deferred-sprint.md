---
type: Plan
title: 'The deferred sprint: a quarter of the list addressed'
description: The sprint of late October 2026 that triages the whole deferred list and addresses at least a quarter of its open entries (110 of 440, at least 50 by code) - what counts, the rule that the list may not grow, the triage pass and its verdicts, the waves in their order, and the count after each.
tags: [plan, deferred, backlog, sprint]
status: stable
generated: { by: claude-code/claude-opus-5-5, at: 2026-11-30T03:36:55Z }
sources:
  - id: owner-2026-11-29
    resource: conversation with the owner, 2026-11-29
    title: 'The owner''s word: the sprint ends'
  - id: owner
    resource: conversation with the owner, 2026-10-28
    title: 'The owner''s scope: a quarter or more of the entries addressed, at least 50 by code; the triage pass approved'
  - id: owner-2026-10-30
    resource: conversation with the owner, 2026-10-30
    title: 'The owner''s verdicts: the proposals accepted as recommended; the large entries after 3.0.0, in order of complexity'
  - id: owner-2026-11-01
    resource: conversation with the owner, 2026-11-01
    title: 'The last pieces examined: the largest areas a 10th large entry, the audit''s leftovers filed, the wiki corrections left low'
  - id: deferred
    resource: deferred.md
    title: 'Deferred: what was left out, for a decision later'
---

# The deferred sprint: a quarter of the list addressed

**Ended on 2026-11-29**, by the owner's word,[^owner-2026-11-29] with 52
open entries (70 items) on the list by `tools/deferred/count.py`. The
rule below that the list may not grow no longer holds; that work is
finished rather than deferred stays the first of `CLAUDE.md`'s Rules.
What follows is the record.

The [deferred list](deferred.md) had grown past what the work can address:
440 open entries (597 counting an entry's items one by one) on
2026-10-28, against a pace at which each finished piece of work adds
entries of its own. This sprint triages the whole list and addresses at
least a quarter of it.[^owner]

## The goal

- **The unit** is a top-level entry of an open section (every section
  but the last, "Settled"), counted by `tools/deferred/count.py`. An
  entry with items of its own closes when all of them do; rewriting it
  down to what is left gains nothing.
- **Addressed** means gone from the open sections, in one of four ways,
  counted apart:
  - **fixed**: done in code, with its tests;
  - **verified**: checked (in the engine, the client, Aurora or the code)
    and found right or already done;
  - **dropped**: not worth doing, by the owner's verdict, deleted with a
    line in the [log](log.md);
  - **settled**: kept as it is by decision, moved to the Settled section.
- **The target:** at least 110 entries addressed (a quarter of 440), at
  least 50 of them fixed.

## The rule: the list does not grow

Work is deferred only when doing it would have real unintended
consequences or would over-implement what was asked (the owner's rule
of 2026-10-28, first of `CLAUDE.md`'s Rules): edge cases, tests, the
manual and checks that can be run here are the work, not entries. For
the sprint, every merge into `develop` closes at least as many
entries as it adds. An agent's brief says so; its report lists the
entries it adds and the ones it closes; the merge review accepts the new
ones or sends the work back. The count is taken before and after each
merge.

## The triage pass

Seven read-only agents, each a part of the list by section (50 to 94
entries, about 6,000 words), propose for every entry:

| Field | What |
|---|---|
| verdict | `already-fixed`, `duplicate`, `verify`, `fix-S`, `fix-M`, `fix-L`, `waits`, `drop?`, `settle?` |
| evidence | for `already-fixed` and `duplicate`, a `file:line`, a test or the other entry; for `verify`, how it would be checked |
| cluster | the code it touches (crate and file), so that entries in one place go to one worker |
| needs / unblocks | other entries it waits on or makes cheaper |
| builder | whether a builder, issue or review asked for it |

No agent drops or settles anything: `drop?` and `settle?` are proposals
for the owner. A sample of `already-fixed` claims is checked before the
owner sees them. The owner marks verdicts on a triage page; the verdicts
land in `deferred.md` itself.

## The waves

1. **Wave 0, no code:** duplicates merged, `already-fixed` entries
   closed with their evidence, the owner's drops and settles, and the
   seven questions waiting on builders, which by the owner's rule of
   2026-10-12 are dropped on 2026-11-12 without an answer. Entries that
   wait on someone else (El Grillo's tiles under Direct3D 12,
   Troubletcat's dropdown under Windows, Heed's interior) are waits, not
   work.
2. **Wave 1, verification:** the entries that need only a check, batched
   by oracle: one session driving Aurora, one the game client, one the
   engine. Each closes its entry or turns it into a sized fix.
3. **Waves 2 and after, fixes:** four worktrees at a time, each worker
   5 to 8 entries of one cluster. In a cluster, the entry of "Written
   more than once" that it holds goes first. Builders' entries before
   the owner's notes; the L entries are weighed for what they unblock.

## The count

| When | Open entries | Items | Fixed | Verified | Dropped | Settled |
|---|---|---|---|---|---|---|
| 2026-10-28, start | 440 | 597 | 0 | 0 | 0 | 0 |
| 2026-10-28, wave 0 (the owner's verdicts) | 330 | 485 | 0 | 6 closed, 3 merged | 53 | 48 |
| 2026-10-28, wave 2 (four packages merged) | 299 | 451 | 31 | 9 | 53 | 48 |
| 2026-10-28, wave 3 (four packages merged) | 266 | 405 | 63 | 10 | 53 | 48 |
| 2026-10-29, wave 1 (Aurora, client, engine) and fix packages 01 to 09 merged | 177 | 294 | 147 | 40 | 53 | 63 |
| 2026-10-29, the thirteen small-fix packages merged | 161 | 275 | 173 | 41 | 53 | 63 |
| 2026-10-29, the owner's verdicts on the proposals | 132 | 243 | 173 | 41 | 54 | 77 |
| 2026-10-30, the medium-fix wave (thirteen packages), the second client batch and the owner's further work (7z and rar, NWSync upload, CI time) merged | 107 | 215 | 228 | 47 | 54 | 82 |
| 2026-10-30, the third and fourth client batches, way B and wave 5 (five packages) merged | 92 | 185 | 262 | 55 | 54 | 83 |
| 2026-10-30, the second Aurora batch, the fifth client batch and the frame budget merged | 83 | 168 | 275 | 62 | 54 | 85 |
| 2026-10-30, the owner's verdicts, round two | 76 | 157 | 275 | 62 | 55 | 91 |
| 2026-10-30, wave 6 (two packages), Advanced Search's OR/NOT and the hak names merged | 71 | 150 | 287 | 63 | 55 | 98 |
| 2026-11-01, the last pieces examined: one closed, the performance audit's six leftovers filed as one entry (the owner's word) | 70 | 154 | 288 | 63 | 55 | 98 |

## After 3.0.0

The large entries (L) stay open for after 3.0.0, to be taken in order
of complexity, least first (the owner's word, 2026-10-30; each entry of
the [deferred list](deferred.md) says its place):

1. ~~What scripts reach by a number, followed by the usage walk (Haks in
   the GUI: a day or two).~~ Done after 3.0.0 (2026-10-30): read from
   the compiled scripts (`mg_script::ncs`).
2. ~~GFF paths as strings, built once (Written more than once:
   mechanical).~~ Done after 3.0.0 (2026-10-30): one path, `mg_gff::GffPath`,
   and a typed place (`mg_module::refs::Location`).
3. ~~New strings written to a talk-table range from a blueprint
   (Blueprint editors and inventories).~~ Done after 3.0.0 (2026-11-02):
   [text typed into the talk table](typed-text-proposal.md).
4. ~~Text put in the talk table as it is written (Custom content data).~~
   Done with 3 (2026-11-02): one design, every localized-string field
   typed, a range the project keeps, reuse asked first.
5. ~~Typing in a very large script, an editor that lays out the lines in
   sight (The code itself).~~ Done after 3.0.0 (2026-11-02): each line
   laid out and kept, a change laying out the lines it touched
   (`script_layout`), egui's own editor kept.
6. ~~Lists across several blueprints in Edit Together (Bulk editing).~~
   Done after 3.0.0 (2026-11-02): [every list page edited on
   each](lists-together-proposal.md), and Advanced Search's list
   changes through the same rules.
7. ~~Installing updates from the app (The install, starting and crashes;
   GitHub issue 28).~~ Done after 3.0.0 (2026-11-02):
   [installing updates from the app](update-install-proposal.md), each
   package checked against the release's SHA256SUMS signed with
   minisign (`mg-update`); Windows and macOS wait to be tried there, and
   the first signed release on the owner's key.
8. ~~Plugins beyond API 0.4: more kinds of things to add, exporters,
   importers, wizards and panels (Automation).~~ Done after 3.0.0
   (2026-11-02): plugin API 0.6, designed in the
   [proposal](plugin-proposal.md#api-06-exporters-importers-wizards-and-panels-2026-11-02).
9. Plugins beyond API 0.4: a builder's terrain tool as the measure,
   sculpted terrain inside Moonglow (Automation).
10. The largest areas in full view: fewer draws, or render bundles for
    what doesn't move (Frames; the owner's word, 2026-11-01).

[^owner]: The owner's scope, 2026-10-28: a quarter or more of the entries addressed, at least 50 by code; the triage pass approved.
[^owner-2026-11-29]: conversation with the owner, 2026-11-29.
