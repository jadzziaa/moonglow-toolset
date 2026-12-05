---
type: Report
title: 'Adversarial review: 5.16.0 hygiene, complexity, performance, duplication, and dead code'
description: 'Dated record (2026-12-05, branch adversarial-review-5-16, 9e3662c59..0c88a6fb7) of the whole-workspace adversarial review at v5.16.0: every finding with its place, the failure or the measurement that proved it, and what was done; the gates and the timing suites before and after; and the questions left for the owner, each with a line to answer by.'
tags: [review, bugs, performance, refactoring, dead-code, duplication, testing]
generated: { by: claude-code/claude-opus-5-5, at: 2026-12-05T15:08:47Z }
sources:
  - id: owner
    resource: human:august
    title: 'The ask (2026-12-05): an adversarial code review of the whole workspace as of v5.16.0: code hygiene, needless complexity, performance, deduplication, dead code, and the correctness bugs met on the way; every finding verified'
  - id: commits
    resource: git log 9e3662c59..0c88a6fb7 on branch adversarial-review-5-16
    title: 135 commits (166 files changed, 5069 insertions(+), 1750 deletions(-))
  - id: review-5-1
    resource: adversarial-review-5-1.md
    title: 'The review before this one (v5.1.0, 2026-11-23): its findings are not repeated here, and its fixes were checked for holding'
  - id: review-2026-11
    resource: review-2026-11/index.md
    title: The code review of 9 November 2026 (3.18.1), with what became of each finding
  - id: suites
    resource: crates/mg-ui/tests
    title: 'The release timing suites at 3440x1400, budget 6.94 ms: frame_perf.rs, editor_perf.rs, world_perf.rs, nui_perf.rs, each run twice under the quiet lock before and after'
  - id: rulings
    resource: human:august
    title: 'The owner''s answers (2026-12-05) to the 18 questions, done on branch ar516-rulings'
  - id: tdod-haks
    resource: /home/august/Projects/tdod-module/build/hak
    title: The Domains of Dread haks (MOONGLOW_HAKS) for game_shaders_frames_at_144
---

# Adversarial review: 5.16.0 hygiene, complexity, performance, duplication, and dead code

The owner asked for an adversarial review of the whole workspace as of
v5.16.0 (tag `v5.16.0`, `101d16a6b`; the branch starts one packaging
commit later, at `9e3662c59`).[^owner] The scope was code hygiene,
needless complexity, performance, duplication, dead code, and the
correctness bugs met on the way. "Adversarial" meant verified: a bug
has a test that failed before its fix, a performance finding has a
number before and after, and a deletion or a merge has a search that
shows nothing else uses the code, the separate Moonglow Viewer
repository included.

The work is on branch `adversarial-review-5-16`: 135 commits of code
on `9e3662c59`, the last of them `0c88a6fb7`, which every gate and
timing below was run on; the commit of this report follows
it.[^commits] Nothing was pushed.

## The result in short

- **The reviewers made 114 numbered findings. 94 are fixed**, each
  subject in its own commit: 3 of high severity, 14 of medium, 77 low.
  2 were measured and left as they are (the fix would have been slower,
  or not safe). 18 wait on the owner, in 11 of the 18 questions below.
- **About 25 more fixes** came from the sweeps (code written twice,
  public code and dependencies nothing uses, Clippy's stricter pass),
  from the tests that had fallen behind, and from the siblings and
  follow-ups the fixers noticed.
- **1 finding of high severity waited on the owner** (`mg serve
  --real-user-dir` overwrites a player's own module file: question 1).
- **The owner answered the 18 questions on 2026-12-05**: 16 are done
  on branch `ar516-rulings`, and 2 keep the code as it is (questions 12
  and 14). Only a test command's leftovers on Windows wait (question
  9).
- **Two release timing suites could not run at v5.16.0** (their tests
  had fallen behind the interface, so the persistent-world budgets and
  most of `frames_at_144` went unchecked). Both run to the end again.
- **The review made three faults of its own and caught each**: see
  [what the review itself broke](#what-the-review-itself-broke-and-caught).

## How it was done

1. **A baseline on the clean tree**: both test commands, the three
   Clippy commands, `cargo fmt --check`, and the four timing suites,
   each twice under the quiet lock.
2. **Sixteen reviewers, read-only**, each over one part of the
   workspace, reading hardest what changed since v5.1.0 (`git log
   v5.1.0..v5.16.0`) and whole every file that is new since then. The
   parts: the area view; the shell, settings, and Problems; widgets and
   lists; the blueprint editors; the viewers; the script editor; the
   other editors and plugins' UI; the kit (`mg-uikit`); `mg-area`,
   `mg-edit`; `mg-rules`, `mg-plugin`; `mg-lock`; `mg-module`; the
   formats, `mg-nwsync`, `mg-resman`; `mg-render`; `mg-preview`,
   `mg-mdl`; and `apps/mg`.
3. **Three sweeps by script**: whether the fixes of the 5.1 review
   held; public items with no user, unused dependencies, layering, and
   code written twice (clones of eight lines or more); and the baseline
   itself.
4. **Fixers, each in its own worktree with its own `target/`**: a bug
   got its failing test first, a performance finding its measurement
   first. A finding that did not fail or did not measure was dropped.
   Five waves, the later ones for the siblings and follow-ups the
   earlier fixers noticed and for the merges left for last.
5. **The whole gates on the merged head**, and the timing suites twice
   more.

Model tiers: the reviewers and most fixers ran as Opus, the mechanical
batches as Sonnet; the plan, the triage, the checks of what came back,
and the merges were Fable's.

## Gates

| Gate | v5.16.0 (`9e3662c59`) | Head (`0c88a6fb7`) |
| --- | --- | --- |
| `cargo fmt --check` | clean | clean |
| `cargo clippy --workspace --all-targets` | 0 warnings | 0 warnings |
| Clippy, the hand-run mg-ui tests | 0 warnings | 0 warnings |
| Clippy, the client tests | 0 warnings | 0 warnings |
| Clippy with `redundant_clone` and `needless_collect` (libraries) | 6 warnings | 0 warnings |
| `cargo test --workspace --exclude mg-corpus-tests --lib --bins --tests` | 54 binaries: 6234 passed, 0 failed, 80 ignored | 54 binaries: 6289 passed, 0 failed, 80 ignored |
| `cargo test -p mg-corpus-tests --release --tests` | 7 binaries: 283 passed, 0 failed, 8 ignored | 7 binaries: 283 passed, 0 failed, 8 ignored |

The first run of the first test command on the head had one failure,
`mg-testkit`'s `quiet_tests::the_script_names_the_holders_on_the_repositorys_disk`
("the machine is still busy after 1 s"): a timing run of this review
was waiting for the same lock beside it. Run again with nothing beside
it, the command passes whole, which is the row above.

The corpus tests found the game at Steam's default path. `NWN_ROOT`,
`MG_TDOD`, and `MOONGLOW_HAKS` were not set for them, so eight tests
skipped what needs a builder's haks, the same eight before and after
(three for `tdod_p_tap.hak`, one for TDoD's palette, one for the shader
programs of a builder's hak, one for `MOONGLOW_HAKS`, one for
`MG_GHOST_FOUNTAIN`, one for `MG_TDOD`). The full-corpus run
(`MOONGLOW_FULL_CORPUS=1`) was not made: it is the release's check.

The Windows build was checked by cross-compiling, since this review
changed a Windows-only arm (LK2): `cargo check --workspace --target
x86_64-pc-windows-gnu` and `cargo check -p mg --target
x86_64-pc-windows-gnu --all-targets` both finish with no warning on
the head. Nothing was run on Windows or macOS.

## Timing suites

The four suites at 3440x1400 against the budget of 6.94 ms, each run
twice before and twice after, each run alone under the quiet lock
(`tools/locks.sh hold quiet`).[^suites] `game_shaders_frames_at_144`
ran by itself with The Domains of Dread's haks.[^tdod-haks]

| Suite | v5.16.0 (`9e3662c59`), both runs | Head (`0c88a6fb7`), both runs |
| --- | --- | --- |
| `editor_perf` | 6 passed | 6 passed |
| `nui_perf` | 8 passed | 8 passed |
| `world_perf` | **failed**: a panic at `world_perf.rs:147`, before any budget of the open module was checked | 1 passed, every budget row "ok" |
| `frame_perf` (without the next) | **17 passed, 1 failed**: `frames_at_144`, a panic at `frame_perf.rs:1041`, everything after the creature's pages not run | 18 passed |
| `game_shaders_frames_at_144` | 1 passed | 1 passed |

The two failures were tests that had fallen behind the interface
([Tests](#tests)). For those two tests, "before" below is the release
tree with the two test-only fixes and nothing else, timed twice the same
way.

Every figure the suites print, row by row, after against before (the
mean of the two runs each):

| Suite | Rows in both | After ÷ before, median | Quartiles |
| --- | --- | --- | --- |
| `editor_perf` | 63 | 0.98 | 0.95 to 0.99 |
| `nui_perf` | 45 | 1.00 | 0.99 to 1.00 |
| `frame_perf` | 614 | 0.96 | 0.93 to 0.98 |
| `game_shaders_frames_at_144` | 283 | 0.98 | 0.95 to 1.00 |
| `world_perf` (against the release tree with the test's fix) | 49 | 0.94 | 0.89 to 0.96 |
| `frames_at_144` (the same) | 224 | 0.95 | 0.91 to 0.96 |

Two runs of one tree differ by about 5% at the median, so the suites as
a whole are no slower, and the 2% to 6% they are quicker is at the edge
of the noise: it is not claimed as a gain. The gains that are claimed
are the fixes' own measurements, in the tables below.

Rows to know, in ms (run 1 / run 2):

| Row | Before | After |
| --- | --- | --- |
| Area of 5,000 placeables, one selected, dragged (known over) | 10.45 / 10.16 | 10.15 / 9.97 |
| Area of 5,000 placeables, all selected, dragged (known over) | 13.29 / 12.49 | 12.90 / 12.65 |
| Area of 5,000 placeables, all selected, still | 2.99 / 2.36 | 2.10 / 2.01 |
| area084 (676 tiles, 549 objects), all selected, walkmesh | 8.40 / 7.61 | 6.84 / 6.66 |
| woods, Shaders on, walkmesh (known over) | 18.65 / 18.77 | 18.82 / 18.83 |
| Grass, "grown again (a drag's frame)" (not checked: question 15) | 13.28 / 13.60 | 12.98 / 12.99 |
| The wide creature, first frame | 83.37 / 62.27 | 61.74 / 64.30 |
| A script of 13,869 lines, open | 24.92 / 23.83 | 22.73 / 23.26 |
| Persistent world, open (25,028 resources, 71 layers) | 72.22 / 91.26 | 74.67 / 79.26 |
| Persistent world, references again (indexed) | 11.82 / 12.39 | 8.05 / 7.86 |
| Persistent world, custom item palette (8,000), a frame | 2.48 / 2.57 | 2.09 / 2.04 |

Rows marked over the budget: in `frame_perf`, 25 different rows in
either run before and 7 after, none of them new; the rows of area084
sit at the budget's line (6.7 to 7.5 ms), so this count moves with the
noise. In `game_shaders_frames_at_144`, the same 22 rows before and
after, all of them the known ones of the woods area.

**Rows that looked slower, and what they were.** Four rows were slower
in one or another pair of runs, and each was run again turn about
against the release tree, alone under the quiet lock:

- *Persistent world, open*, and *the last area in the viewer* (122 ms
  and 166 to 173 ms in two pairs of runs, against 72 to 118 ms): the
  same on both trees. Five runs each, open: 76 to 139 ms on the release
  tree, 74 to 120 ms on the head; the area: 82 to 102 ms and 82 to
  89 ms. The first run after a build is the slow one on either tree. A
  `git bisect` on the open row named a commit that only removes a
  redundant `if`: the row's noise, not a cause.
- *Grass, first frames at 4x MSAA* (11 to 12 ms, and 22 ms in four of
  the six later runs of the whole file): the same on both trees. The
  test run by itself, five times each: 11 ms every time on either tree,
  and the other four first frames within 1 ms of each other.
- *Talk table, Find begun again each frame* (about 2.1 ms, and 3.1 ms
  in most later runs): **slower on the head in about half its runs**,
  and still under half the budget. Five runs each: 1.7 to 2.3 ms on the
  release tree; 2.2, 2.2, 3.1, 3.2, and 3.2 ms on the head. A run of
  the head is in one mode or the other. A `git bisect` named
  `b9eccd491` (AR7), which changes one function of `mg-area`'s
  walkable surface: code no frame of the talk table runs. With that
  commit alone reverted on the head, six runs of six are quick again;
  the head beside it, three of six. So the cause is where the program's
  code and data fall in memory, which any change can move, and not what
  the commit does; AR7 stays. Where the extra millisecond goes inside
  the frame was not found.

## Findings fixed

Places are as at v5.16.0. "Test" names the test that failed before the
fix, with what it said.

### High

| ID | Place | What was wrong, and the proof | Commit |
| --- | --- | --- | --- |
| PV1 | `crates/mg-mdl/src/binary.rs:350-355` | A compiled model whose face names a vertex past its node's vertices made `Model::read` panic (the rule: parsers never panic). Test `binary::tests::a_face_past_the_vertices_is_left_out`: "index out of bounds: the len is 3 but the index is 5". The face is left out; on a walkmesh it keeps its place as a face with no area, so that the numbers in the tree's leaves stay right (the first fix alone made decompile and compile write a stale tree: `Err("a leaf names face 2 of 2")`). The text reader had the same two cases (`left: 2, right: 3`), and a face row with too few numbers a third. | `88da98c5c`, `1e27a59f4`, `efda356b1`, `a14ff5271` |
| CL1, CL2 | `apps/mg/src/serve.rs:219-233` | The guard that says "a server is running" was a bool: under `mg watch --serve --test` the end of a test run's server cleared it, so Ctrl+C no longer stopped the served server, and a Ctrl+C during a restart was lost. Test `serve::tests::ctrl_c_is_kept_for_the_outer_server_and_across_a_restart`. It is a count now. The follow-up: a Ctrl+C during a test run that is not inside a server was forgotten when the next server started ("the served server does not forget a Ctrl+C"); the watch ends there now (question 14). | `a307c2ca3`, `32425471d` |
| VW1 | `crates/mg-ui/src/hak_view/panels.rs:153` | A hak's model views never let go of their egui textures: each model looked at stayed in GPU memory until the window closed. A view that draws no picture was not let go of either (VW4). | `724f46b13`, `58edae844` |

### Medium

| ID | Place | What was wrong, and the proof | Commit |
| --- | --- | --- | --- |
| AR1 | `crates/mg-edit/src/lib.rs:660-676` | A command that failed part way left the module's bytes changed, so the next save wrote half an edit: the 5.1 review's rollback fix no longer held. The existing test `failed_commands_change_nothing`, made to look at the bytes, failed. The module gets its bytes back. | `a4a81a7a1` |
| AR2 | `crates/mg-area/src/lib.rs:1039` | A commit of many objects searched every changed object for each object: with 30,000 objects and 5,000 changed (release), `touched_objects` 10.8 ms to 0.57 ms, `place_objects` 71.1 ms to 1.6 ms. | `820c67fa5` |
| AV1 | `crates/mg-ui/src/area_view/ruler.rs:114-122` | The Ruler, Onto Objects, and "the surface below" walked every placeable's and door's meshes with no box test: 5,000 placeables (debug), `ruler_point` 1.79 ms to 0.21 ms, `put_down_at` 1.87 ms to 0.22 ms, the same results. Its sibling `surfaces_at` (Page Up, Page Down, the ghost): 0.804 ms to 0.202 ms a place, 6,602 places with the same bits. | `d2bf58c98`, `4edf6b2b7` |
| BP1 | `crates/mg-ui/src/blueprint/creature.rs:141-146`, `creature_wizard.rs:237-243` | A creature's challenge rating read its worn items from the saved module, not from the edited documents. Test `creature_challenge::the_rating_counts_a_worn_item_as_edited`: "Calculated is 8.07, from the edited item". | `2e6b591ea` |
| BP2, RP2 | `crates/mg-ui/src/blueprint/creature.rs:168-176` | Advanced's Calculated worked the whole rating out on every frame: 24 resource reads an idle frame to 3 (a creature wearing ten stock items). The frame's time did not move measurably (0.63 to 0.83 ms before and after). | `2e6b591ea`, `3445f21d9` |
| BP3 | `crates/mg-ui/src/palette_delete.rs:68-70` | A palette Delete parsed every area's GIT whole and kept all of them for the session: 300 areas, the first Delete 29 ms to 4 ms, 300 areas kept to none. A later Delete is slower than it was (1.4 ms to about 4 ms), nothing being kept. Its sibling Update Instances (`bulk.rs`): 15.6 ms to 2.7 ms, 300 kept to none. | `94535842e`, `b8a485722` |
| FM1 | `crates/mg-nwsync/src/fetch.rs:318` | A data file was read to a limit far above its declared size. The limit is the declared size, a 256th more, and 1 MiB. A cap on the declared size itself is question 7. | `d399a11bc` |
| FM2 | `crates/mg-nwsync/src/haks.rs:342-375` | NWSync sizes read every data file whole to learn a number in its first 16 bytes: 273.9 MB read to 11.55 MB (the game's storage, 4,000 files), 270.2 MB to 0.06 MB (cache files). | `75da5daa2` |
| PV2 | `crates/mg-preview/src/play.rs:364-368` | `Player::step` went round a loop far shorter than its step once a round: a hak's model with a loop of no length to speak of hung the window. Test with a deadline of 10 s. Whole rounds are one sum now, and the rounds whose events are heard are capped (4,096). | `3029c9bdf`, `74f07cdc1` |
| RN1 | `crates/mg-render/src/renderer/kept.rs:156-166` | Moonglow's own water lost its texture while it was drawn. Test `moonglow_s_own_water_keeps_its_texture_while_drawn`: `let_go: 1`. | `67730d6ca` |
| RP1 | `crates/mg-plugin/src/runtime.rs:1719-1775` | Every `ctx.project:set_claim` call kept a cell with no limit: a plugin could take any amount of memory past the job's 512 MB budget. Each cell is kept once, with its last value, and counted against the budget (the manual's plugin API chapter says how). | `e1259ad7f` |
| SH1 | `apps/moonglow/src/main.rs:215-225` | An option changed in a second Moonglow window was undone by this window's second save after it. A setting written twice in `app.ron` lost every other setting (it was an "unconfirmed" suspicion: it held). | `085b1daef`, `b548aa795` |
| UK1 | `crates/mg-ui/src/shell.rs:5970` | A dock section's seam stopped at 80 points while the sections are laid out with their own least heights. Test `journal_factions::a_seam_dragged_far_up_keeps_the_section_s_own_least`: "the share kept is the height drawn: 80.122 for 132". | `539f16bdb` |
| VW2 | `crates/mg-ui/src/test_command.rs:143-197` | A test command that ended before its server answered left the game without its join. The second half (processes the command left behind) is question 9. | `b8c8c82df` |

### Low: bugs

| ID | Place | What was wrong, and the proof | Commit |
| --- | --- | --- | --- |
| AR3 | `crates/mg-area/src/walk/query.rs:556-566` | A walk towards a far or infinite point never ended. | `2e45a4ef8` |
| BP4 | `crates/mg-ui/src/blueprint/encounter.rs:265-275` | An encounter's Unique box rewrote `SingleSpawn` as a BYTE whatever the file had (lossless editing). Test `blueprints::an_encounter_s_unique_box_keeps_the_field_s_type`: `Some(Byte(1))` for `Some(Int(1))`. | `ef75b5883` |
| CL3 | `apps/mg/src/main.rs:2689-2691` | A save handler under `mg set` did not read the NWSync storage of the user folder, as `mg plugin` does. | `5c28e44e5` |
| CL4 | `apps/mg/src/main.rs:4388` | `mg pack DIR -o DIR/name.hak` packed the archive into itself; a temporary archive a crash left failed the next pack (`"x.hak.moonglow-tmp" is not a resource name like classes.2da`). | `2b355c940`, `b5a07e138` |
| CL5 | `apps/mg/src/main.rs:4566-4573` | `mg watch --serve --mod` wrote the module copy in place, so a reader could see half of it. Now tested. | `e10a71bf3`, `95ab2f588` |
| ED7 | `crates/mg-ui/src/gff_view.rs:465` | A Raw Fields list that shrank past an open item drew blank room. Test: "its 100 items' room: 57500 of 2300". | `1d4756cdc` |
| LK2 | `apps/mg/src/lock.rs:244` | `mg lock` on Windows reported a crashed command as a success. | `0ad4bb811` |
| MD2 | `crates/mg-module/src/server_dir.rs:92` | The players-file refusal ran two sentences together. | `03d80edb2` |
| PV3 | `crates/mg-preview/src/compose.rs:1350-1351` | Picks, crossings, and `seen_area` took each drawn triangle twice. | `25bdb69b9` |
| RN2 | `crates/mg-render/src/particles.rs:554-561` | Particles went to NaN when their emitter was scaled to nothing. | `1a679ad45` |
| SC2 | `crates/mg-ui/src/script_layout.rs:313-336` | The script editor's horizontal scroll range never shrank when the widest line went. | `91edd08d8` |
| SC3 | `crates/mg-ui/src/script_field.rs:464-469` | A script field's drop list kept its old names after Reload Resources. | `b9efa0c04` |
| SH2, SH5 | `crates/mg-ui/src/recovery.rs:602`, `lib.rs:5446-5448` | An untitled script alone made a recovery copy of an unchanged module; the "module has unsaved work" test was written twice. | `048087e75` |
| UK3 | `crates/mg-uikit/src/labels.rs:99-116` | The walks to a field's label did not end at an input a point wide. Test: `Err("label_in never ended")`. | `6c557e3b6` |
| WG2 | `crates/mg-ui/src/widgets.rs:6924` | Letters typed to a dropdown did not fold accents ("e" never reached "Élan": `Some(2)` for `Some(1)`), in a second copy of the lists' rule. | `c47d977c9`, `6c9cb443a` |
| WG5 | `crates/mg-ui/src/widgets.rs:4132-4134` | Shift+F10 in a text field lit a row that is off, so Enter did nothing. Test `fields::shift_f10_lights_the_menu_s_first_row_that_is_on`. | `001db04e0` |

### Low: performance

| ID | Place | Measured | Commit |
| --- | --- | --- | --- |
| AR4 | `crates/mg-ui/src/area_view.rs:3320` | An objects-only refresh built the ground again: 0.103 ms an edit saved. | `adeb21fd4` |
| AR7 | `crates/mg-area/src/walk/query.rs:289-291` | Taking the objects out of the walkable surface emptied its cells one object at a time; now at once. | `b9eccd491` |
| AV2 | `crates/mg-ui/src/layers.rs:246-247` | Plugin layers cloned a plugin's manifest each frame and searched the objects for each mark. | `d75627f31` |
| ED2 | `crates/mg-ui/src/plugins.rs:2135-2141` | A command's resources counted with a search per edit: 25,000 edits, 710 to 845 ms down to 0.7 ms. | `244c7307f` |
| MD3 | `crates/mg-module/src/nwnx.rs:489` | NWNX script use tokenized each script more than once: 154.0 ms to 86.0 ms a call (5,000 scripts). | `0b0e78147` |
| MD4 | `crates/mg-module/src/doctor.rs:3677-3678` | Verify's item-model check judged an item blueprint once a placed item: 18,000 reads to about 20. | `312ac19d7`, `f607a8f38` |
| MD5 | `crates/mg-module/src/doctor.rs:1078-1103` | Verify's custom-resource list walked every layer: 3.28 ms to 0.32 ms a Verify. | `36cbaf1a3` |
| PV4 | `crates/mg-preview` (the lamp model `fx_placeable01`) | A walk over placed objects read the model once a lamp: 1,000 lit placeables (release), 3.9 ms to 2.3 ms. | `44798a0b8` |
| RN3 | `crates/mg-render/src/shadow.rs:741-755` | The lights' shadows took "the lowest receiver" by another rule than the sun's, from a second walk of every receiving mesh each frame. Test `shadow::tests::the_sun_and_the_lights_take_one_floor`: `-3.0` for `0.0`. One rule, and one walk where the sun's shadows are on: 16,000 receiving meshes (release), both plans 0.31 to 0.46 ms down to 0.14 ms. The pictures are the same byte for byte on seven scenes made for it (question 18 is the one case left out). | `0c88a6fb7` |
| SC4 | `crates/mg-ui/src/script_nav.rs:280-288` | Find References read a file once a match: 172 ms to 0.39 ms. | `d1cfd1d07` |
| SC7 | `crates/mg-ui/src/script_field.rs:123-127` | A script field's open drop list built its rows every frame: 8,000 scripts, 313 µs a frame to 30 ns (37 µs when the text or the names change). | `24bb1a4c9` |
| SH3 | `crates/mg-ui/src/problems.rs:128-135` | The Problems filter folded every finding's text at each listing: 20,000 findings, 10.7 ms to 0.045 ms with no filter, 11.2 ms to 0.53 ms with words. | `53db1c85d` |
| SH8 | `crates/mg-ui/src/problems.rs:992-998` | The Problems panel built the Status Bar's job line each frame to read a title. | `792ece781` |
| VW3 | `crates/mg-ui/src/model_view.rs:2367-2379` | A creature form's Appearance worked out its picture's id every frame: 626 µs to 0.07 µs a frame (debug). | `a4f4b8f7d`, `82f0eed25` |
| WG4 | `crates/mg-ui/src/widgets.rs:809-817` | Select Resource's Filter made a `String` of each name at each key: 60,000 names, 11.1 ms to 7.7 ms. | `62efbe27a` |

### Low: written twice, dead, needlessly complex, comments

| ID | What | Commit |
| --- | --- | --- |
| MD7 | FNV-1a, written by hand five times (the build stamps, the resource record, the NUI fingerprint, the light model's name, the game content's hash), is `mg_core::fnv::Fnv1a`. Literal values pin each hash before and after (some are kept on disk). | `aaef74382` |
| (sweep) | `resource_differs`, three copies, is one function in `mg-module`. | `f6f44ceee` |
| FM7 | `Needle::finds_in` takes any string slice; `finds_in_strings` is gone. | `b09b02fad` |
| FM4, FM5 | NWSync's hak writing checks a data file by `unpack_checked`; the cache writes every file through one part-file helper. | `89cb3c42c`, `3e544cbd6` |
| FM6 | The 2DA merge takes the table's default by `pick_borrow`. | `896556191` |
| MD6, MD9 | Hak and script names drop their extension by one function; one rule for a hak's priority (`GameInstall::hak_priority`). | `e83da4f72`, `05ddeafe5` |
| CL6, CL7, CL8 | `mg claims` writes through `mg_module::claims::rewrite`; the project root rule and the NWSync hak progress of `mg` are each written once. | `a3371d1dd`, `a508c2d89`, `295baf06c` |
| AR5, AR6 | The area scene builds the torches' flame with `build_tile`; the walk queries choose the nearest face in one place. | `b8fc286b7`, `a0f5b291c` |
| PV5, PV6 | An item's light and a lighting effect read their `progfx` row by one rule; `bound_to_skeleton` lost a parameter nothing read. | `a2a503cad`, `337fea1ca` |
| VW7 | One `count` and one `megabytes` for `mg-ui` (seven copies). | `dabe7dd09`, `6a1a2faee` |
| ED4, ED5, ED6, ED8 | One `quiet_frame` check in the NUI Creator; `plugin_menu_commands`, an `Option<()>` beside its bool, and a constant `can_add` are gone. | `d11058368`, `02f6d2772`, `143c492e7`, `c002713fd` |
| WG7, RP3, SH7 | A paste on its way was kept twice a frame; a branch of `fraction` and a second `trace::on()` check could not be taken. | `4f8b6ef21`, `a00bc1a7b`, `6200ed9f7` |
| UK5 | The focus ring, painted in six places, is `mg_uikit::paint_focus_ring`. The copies differed in more than the reviewer saw (two take the accent ring from the box's own stroke; three corner radii; one inset), so the function takes the radius and the inset, and the look tests were first made to check each ring's rectangle, corners, and side. | `d355004d3` |
| ED1 | A plugin run's edits go in, or stay out, by one function each (the success was written twice, the rollback three times). The messages and their order are as they were; two tests of the exact lines came first, the held run's failure having had none. | `57bb584a6` |
| UK6 to UK9, UK11, UK12 | Kit: `DockTabs::icons_in`, `PageList::in_view`, `Seen::in_view`, and `StackLayout::panels` are gone; one definition of the empty state's icon side; `tooltip_fill` scans the layers once; `column_seam` clamps plainly. | `3a2c811b8`, `c91386df7`, `f643e80d9`, `11313589d`, `a7b81679d`, `fa8819e9a` |
| (sweep) | Eight public functions nothing used (`info_of`, `list_named`, `outside_references`, `client_log`, `tlk_arc`, `outside_told`, `ask_for_tests`, `paint_switch`), then `Watch::told`; `write_merged` and its like in `apps/mg` (with CL6). | `a9d95482b`, `af2a278d8` |
| (sweep) | Dependencies nothing used: `notify` in `mg-ui`, `mg-ssf` in `mg`; `zip` is a dependency of `mg`'s tests alone. | `eb53314cf`, `4738a05c2` |
| (sweep) | Code written twice, merged where the copies were the same: the area view handles' run-splitting loops; Area Properties' read-only notice; the icon-and-label line of the talk and table panels; the Outliner's navigation keys (six copies) and rows in sight (three); the renderer's late game draws; the table of a box's edges (`mg_render::BOX_EDGES`); the page groups' accessibility bounds; the creature spell lists' columns. | `34c8eb9a2`, `0ff2fb33f`, `283b5bd8c`, `4cfdd6438`, `6a400ca5e`, `59661ce33`, `b6aa6207a` |
| (Clippy) | The six warnings of the stricter pass: three clones and a collect removed, two collects kept on purpose (threads that must all start before the first is waited for) and marked so, as two new ones are. | `b3e3b29c5`, `f776bb2eb`, `db9aec70d`, `37c57c180`, `0adffcb6f` |
| Comments | Doc comments on the wrong item, stale, or doubled: RN4, AR8, MD8, CL10, VW6, SH4, SH6, BP5, UK4, UK10; SH9 (a tooltip's serial comma). | `439b26127`, `55ce5eeca`, `31ea142f9`, `4d913124b`, `0044c798f`, `aa9f4a203`, `2e842e125`, `132bb35c8`, `b37047ff6`, `acb353914` |

### Tests

| What | Commit |
| --- | --- |
| `world_perf::persistent_world_stays_within_budget` panicked at its first click (`world_perf.rs:147`, no "Items (" row) since the Areas group opens out by default (`c78d14ba6`): the test asks for the fitted height, as that commit's own tests do. | `60a83fe56` |
| `frame_perf::frames_at_144` panicked at the creature's pages (`frame_perf.rs:1041`, "Appearance" for "Comments") since the page list became a rail of icons (`fccbc23e6`): the wheel's point was over the fields, where a list takes the wheel. A builder is not stuck there; the test takes its point from the rail as drawn. | `3073ddffb` |
| Four UI tests waited for later work by a count of frames (`palettes.rs`, `tile_swaps.rs`, `inventories.rs`, `preview_panel.rs`): they wait for the work. | `d92a06f08` |
| The conversation tree's drawing without a screen reader (only the rows in sight are drawn) had no test, every app test running with AccessKit: one draws 2,000 lines by hand and checks reveal and a click (ED3). It passed: no fault there. | `8269b06a0` |

Notes for later sessions (`.agdb/knowledge/`) went in with the fixes
they explain: fifteen new ones, and one brought up to date.

## Measured, and left as it is

- **SC5** (`script_wizard.rs:448-482`, the move lists' cache "needless"):
  it is not. The direct form costs 564 µs with a filter where the cache
  costs 33 µs. A note says why (`8ecd02f10`).
- **WG3** (`widgets.rs:6144`, an open long choice list hashes every
  choice each frame): real, 170 µs of a 204 µs frame with 15,000
  choices. The proposed key (the slice's address and length) is not
  safe: a new list can come to the same address with other rows. The
  safe key, a shared list held by its key, was ruled on (question 16)
  and done: 8 ns against 113 µs.
- **Did not hold**: letters typed to a list with no row chosen (every
  host keeps the row the letters went to, so the case of the dropdowns
  cannot be reached in a list); VW1's second place (`close()` was
  right).
- **Not the same, so not merged**: `mg-gff`'s `g16_float` (C's `%.16g`)
  and `mg-core`'s `nim::float` (the shortest digits that read back);
  the two lists of panels in `shell.rs` (one is the panels that take
  arrow keys); the two pairs of builder methods in the kit's `tree.rs`
  (three lines each).

## What the review itself broke, and caught

1. **The first wave did not build as merged.** Two fixes crossed: one
   removed `Needle::finds_in_strings`, another (from a branch that
   still had it) called it. All four fixers of the second wave met it
   at once. The fix is folded into the commit that made the call
   (`53db1c85d`), so every commit of the branch builds `mg-ui`. The
   cause was the order of work: the first wave was merged without a
   build of the merge.
2. **PV2's first fix capped the rounds heard at 16**, and `mg-area`'s
   `a_time_kept_for_days_stays_fine` counts every event of 900 rounds a
   step: 4,896 events heard of 259,272. The fixer had run `mg-preview`'s
   tests, not `mg-area`'s. The whole suite on the merged head found it
   (`74f07cdc1`).
3. **WG2's fix moved the dropdowns to the lists' rule**, whose seed
   with no row chosen is the last row: letters that differ would have
   gone to a last row "Abyss" before a first row "Abbey". Found by
   reading the hand-back, proven by a test (`Some(2)` for `Some(0)`),
   fixed (`6c9cb443a`).


## Questions for the owner

The owner answered all 18 on 2026-12-05.[^rulings] Each answer, and
what was done, is under its question: on branch `ar516-rulings`, not
pushed.

1. **MD1 (high): `mg serve --real-user-dir` writes into the player's
   own `modules/` folder.** `crates/mg-module/src/server_dir.rs:373-376,
   408` copies the served module to `<user>/modules/<name>.mod`, over a
   module of that name the player already has, and `save_copy`
   (`:294-301`) deletes its `.mod.bak`. The manual says the real user
   folder's own files are left alone. A plain refusal also refuses the
   second run of the same project, since Moonglow's own copy is then a
   real file there. Choices: **a** refuse unless the file is Moonglow's
   own copy (a marker beside it says so); **b** serve under a name of
   Moonglow's own (`<name>.moonglow.mod`), never the player's; **c**
   keep it, and say it in the manual.
   Answer: `Q1: a` (or `b`, `c`)

   **Ruled `Q1: b`.** Done: the served module is `<name>.moonglow.mod`
   in the player's `modules/` (`server_dir::served_name`); the player's
   `<name>.mod` and `<name>.mod.bak` are never written or deleted.
   Tests: `the_players_own_module_and_its_backup_are_never_written`
   (`apps/mg`), and an engine test that the server loads a module whose
   file name has a dot (`engine_resource_names`). `--real-user-dir`'s
   help and manual chapters 09 and 11 say so.
2. **AV4: the "on the ground" rule drops a deliberate small lift.**
   `area_view.rs:9914-9921` (`lift_over`) takes an object within 0.25 m
   of the ground as standing on it, so a lift of 0.05 to 0.25 m set on
   purpose (Alt raise, Adjust Location's Z, Onto Objects on a low
   placeable) is gone at the next move or copy; prefabs saved before
   5.16 read their `Lift` raw. Choices: **a** keep a lift the builder
   set by hand; **b** lower the rule to 0.05 m; **c** leave it.
   Answer: `Q2: a` (or `b`, `c`)

   **Ruled `Q2: a`.** Done: a lift of 0.25 m or less set by hand (Alt
   raise, Raise, Raise or Lower to Surface, Drop onto Object, Adjust
   Location's Z, a new object placed on a low placeable) is marked with
   Moonglow's own field `MG_Lifted`, and the rule keeps it; Drop to
   Ground clears the mark, and blueprints made from objects never carry
   it. Test: `paste_steps::a_small_lift_set_by_hand_is_kept` (a mutation
   check showed it fails without the mark). Manual chapter 04.
3. **AV3: the Traps readout names nothing for a locked, trapped door or
   placeable** while its red box is drawn (`area_view.rs:1897`).
   Choices: **a** name it; **b** leave it.
   Answer: `Q3: a` (or `b`)

   **Ruled `Q3: a`.** Done: the readout's pick takes locked objects too.
   Test: `traps.rs` (the locked, trapped chest is named).
4. **SC1 (medium): saving an untitled script over a script that is open
   and unsaved in another editor** replaces that editor's text silently
   and leaves two tabs of one script (`script_field.rs:584-589`).
   Choices: **a** refuse, with a message; **b** ask; **c** replace, and
   close the second tab.
   Answer: `Q4: a` (or `b`, `c`)

   **Ruled `Q4: b`.** Done: Save Resource's button becomes **Replace**
   with the warning "NAME.nss is open in another editor with changes
   that are not saved. Replace them?"; the second press replaces that
   editor's text and closes its tab, so one tab is left. Test:
   `script_fields::saving_over_a_script_open_with_unsaved_changes_asks_first`.
   Manual chapter 07.
5. **SC6: script bookmarks do not follow their text** when lines are
   added or removed above them (`script_view.rs:257-260`). Choices:
   **a** make them follow; **b** leave it.
   Answer: `Q5: a` (or `b`)

   **Ruled `Q5: a`.** Done: every edit, undo, and redo moves the
   bookmarks below it with their lines; a bookmark on lines that are
   removed goes to the line where they were. Test:
   `bookmarks_follow_their_text`. Manual chapter 07.
6. **WG1 (medium): the lists' cursor keys are written more than eight
   times and do not agree** (`list_keys.rs:84` and the copies): Page Up
   and Page Down step by 10 rows, by the page in sight, or by 15, and
   End with no row chosen differs. One rule would change what some
   lists do. Choices: **a** the page in sight everywhere; **b** 10 rows
   everywhere; **c** leave them.
   Answer: `Q6: a` (or `b`, `c`)

   **Ruled `Q6: a`.** Done: one rule in `list_keys` (`page_rows`: the
   rows in sight less one; `step`: with no row chosen, the first row,
   and End the last), which every list with page keys now calls. What
   changed: from 10 rows to the page, the module tree, the Outliner's
   objects, the resource browser, the talk table, the tileset's tiles,
   the Open Script list, and the closed dropdowns (a page of their open
   list); from 15 rows, the 2DA grid; the 2DA panel's choice list from 8
   to 7 (8.5 rows in sight); the page less one where it was the whole
   page, in the Outliner's other lists, the NUI tree, and Quick Open;
   the Outliner's table bookmarks, a page instead of to the ends. With
   no row chosen: the report tables, Find's lists, and Problems no
   longer go from past the last for Up, Page Up, and Home; End in the
   resource browser and the hak table goes to the last row (it went to
   the first); the palettes go to the first row for Up and Page Up (they
   went to the last). Not changed: text fields, the script editor, the
   log's scroll, and the galleries (already a page of picture rows).
   `PageList` is kept (question 12). The talk table's hint says "By a
   page". Tests: `a_page_is_the_rows_in_sight_less_one`, the tree's
   steps, three UI tests updated to the page, and page keys added to
   the module tree's, the resource browser's, the tileset tiles', and
   Open Script's tests. With `page_rows` forced to one row, 12 UI tests
   fail; the hak table, the report tables, Problems, and the NUI tree
   have no page test of their own. Manual chapters 01, 02, and 05.
7. **FM1: a cap on the size an NWSync manifest may declare for one
   file.** The largest resource seen on this machine is 49.8 MB.
   Choices: **a** 256 MiB; **b** no cap; **c** another number.
   Answer: `Q7: a` (or `b`, or `c 512`)

   **Ruled `Q7: a`.** Done: `fetch::MAX_FILE_SIZE` (256 MiB): a larger
   file is refused with the size the manifest says, and not tried again.
   Test: exactly 256 MiB is fetched, one byte more refused. Manual
   chapter 09.
8. **FM3: `server_key` folds `/`, `:`, and `_` to one character**
   (`mg-nwsync/src/cache.rs:79-88`), so two repositories can share one
   `latest/` file. The fix renames the cache's files once (a builder's
   cache is fetched again, or moved over). Choices: **a** fix it, and
   move the old files over; **b** leave it.
   Answer: `Q8: a` (or `b`)

   **Ruled `Q8: a`.** Done: `server_key` keeps `a-z`, `0-9`, `.`, and
   `-`, writes every other byte as `_xx`, folds the host to lower case,
   and escapes a trailing dot and Windows' device names; the first ask
   for a server moves its old file to the new name (of two addresses
   that shared one old file, the first to ask takes it and the other
   fetches again). Tests in `cache.rs`.
9. **VW2, the second half: processes a test command leaves behind.**
   When the command's shell has ended and its group still holds
   processes, should the next Test stop them? Choices: **a** yes;
   **b** leave them.
   Answer: `Q9: a` (or `b`)

   **Ruled `Q9: a`.** Done (Unix): a test command whose shell ended with
   processes left in its group stays the test that runs; the log says
   so, and the next Test (or closing the window) stops the group. Test:
   `test_command` (a unix test). On Windows a command's leftovers are
   not seen (filed in `deferred.md`). Manual chapter 09.
10. **VW5: a hak save whose changes could not be read back**
    (`hak_view.rs:2194-2200`): offer to unpack the hak whole again?
    Choices: **a** yes; **b** leave it.
    Answer: `Q10: a` (or `b`)

    **Ruled `Q10: a`.** Done: the log says that the save's changes could
    not be read back, the notice says that the source does not have all
    the hak's changes, and Update Source unpacks the whole hak, as
    saved, into the source (`hak_source::unpack_whole`), until that
    succeeds. Tests: `the_whole_hak_is_unpacked_into_its_source`
    (mg-module) and
    `hak_panels::a_save_whose_changes_cannot_be_read_offers_the_whole_hak`
    (the hak's file cut short under the editor). Manual chapter 03.
11. **SH1, the second half: should a window show an option another
    window changed** before it is started again? It keeps the other
    window's change in the file now, and shows its own. Choices: **a**
    show it at once; **b** as it is.
    Answer: `Q11: a` (or `b`)

    **Ruled `Q11: a`.** Done: each window watches the settings file (a
    thread, once a second), takes in every option of Tools › Options
    that it did not change itself (`Settings::taking`, through
    `OptionsDraft::apply` as Options › OK), and saves a setting changed
    in it within a second. Each window keeps its own layout (the docks',
    panels', and windows' sizes, the panels shown, what is open), which
    is not an option. Another game folder, user folder, or language
    edited goes as Options › OK does (the game's data read again, after
    the question about unsaved work), asked once while it waits or is
    refused. Tests: `another_window_s_option_is_taken_at_once`
    (settings), `settings_another_window_saved_are_taken_at_once`, and
    `settings_taken_are_the_options_and_stay_while_the_window_draws`.
    The window's watch and take were run once on the off-screen
    display: Light theme set in the settings file from outside, and the
    open window took it within a second and was drawn light. (The
    off-screen display shows a window's new frames only after an input,
    a theme set in the window itself too.) Manual chapter 10.
12. **Public code with no caller in the toolset or the viewer**:
    `KeptLayout` (`mg-uikit/src/stack.rs:490-539`), `PageList`,
    `ListOutput`, and `PAGE_LIST` (`mg-uikit/src/pages.rs:323-515`),
    `Frame::surface_texture`, `Swing::max_offset`, and 18 public
    functions that only their own crate's unit tests use:
    `nwnt_unkept_label` (mg-gff), `line_moved`, `symbols_for`,
    `script_symbols`, `copy_resref`, `builds_given_up` (mg-ui),
    `from_setting` (mg-render), `scope_transform` (mg-rules),
    `in_outline_order`, `typed_or` (mg-module), `doctor_fix`,
    `saved_copies`, `unflushed` (mg-edit), `scope_matrix`,
    `is_simple_texture` (mg-preview), `list_rule` (mg-schema),
    `opengl_layout_differs` (mg-shader), `resize_grip_rect`
    (mg-uikit).
    Choices: **a** delete them; **b** keep them for the Viewer and the
    Client.
    Answer: `Q12: a` (or `b`)

    **Ruled `Q12: b`.** Kept, nothing changed.
13. **`mg-lock`: seven findings wait for `br55-lock-flakes`**, which
    rewrites the same files and is not merged. LK1 (medium):
    `docs/locks.md:358` tells an outside holder of the display to set
    `MOONGLOW_LOCKS_HELD=display` alone, and the GPU and corpus tests
    then panic ("quiet comes before display"). LK3: the Rust `share`
    lacks the 5 s grace the document and the script have. LK4, LK6: the
    wait loop is written four times and `MOONGLOW_LOCKS_HELD` parsed six
    times. LK5: `display::held_by_ancestor` and `gpu::holding` are dead.
    LK7: a stale holder line is shown as a holder. LK8: the shell does
    not trim spaces in the list. Choices: **a** fix them once that
    branch is merged; **b** drop them.
    Answer: `Q13: a` (or `b`)

    **Ruled `Q13: a`** (`br55-lock-flakes`, `2dccb5ce7`, is in the
    branch). Done: LK1 (`docs/locks.md` step 1: share quiet first,
    export `quiet,display`); LK3 (the Rust share waits up to 5 s past
    the gate); LK4 (`common::wait_for`, one loop); LK5 (the dead
    functions removed); LK6 (`order::parse_held`, one parse); LK7 (a
    holder line is shown only if its PID has the lock file open, else
    the PIDs that do); LK8 (the script trims the list). Tests:
    `past_the_gate_a_share_waits_for_a_quiet_run_ending`, a stale holder
    line, `the_script_trims_the_held_list`.
14. **Ctrl+C during a test run of `mg watch --test` ends the watch**
    (the CL1 follow-up, in the code: `32425471d`). Without `--serve`,
    the watch used to carry on after such a Ctrl+C, the test's server
    alone stopping. The fix for `--serve` made the rule one: Ctrl+C
    ends `mg`. Choices: **a** keep it; **b** only with `--serve`.
    Answer: `Q14: a` (or `b`)

    **Ruled `Q14: a`.** Kept, nothing changed.
15. **A drag on Area Properties › Grass takes 13.3 to 13.6 ms a frame**
    (`frame_perf.rs`, `grass_frames_at_144`, "grown again (a drag's
    frame)"), two frames of 144. The figure is printed and never
    checked; when the test was added (`4bdb6804c`, 2026-10-20) the
    backlog gave it as 0.7 ms. The grass has been reworked since; the
    cause was not looked for. Choices: **a** file it and give the
    figure a budget; **b** leave it a figure.
    Answer: `Q15: a` (or `b`)

    **Ruled `Q15: a`.** Done: `frame_perf`'s grass drag frame has a 16
    ms budget (`GRASS_GROWN`, with its `KNOWN_OVER` entry); measured
    13.92 ms; filed in `deferred.md` (Frames).
16. **WG3: give `RowChoice` the shared list** (`GameData::choice_list`'s
    `Arc`) for long 2DA lists, so that an open list is not hashed each
    frame (170 µs a frame at 15,000 rows; 25 callers in 15 files
    change). Choices: **a** do it; **b** leave it.
    Answer: `Q16: a` (or `b`)

    **Ruled `Q16: a`.** Done: `row_choice` takes a table's shared list
    (`ChoiceRows::Shared`, from the `Arc` that `table_choices` gives)
    and tells it by its address, the key holding the `Arc` so that no
    other list can come to that address while the key is kept; borrowed
    rows are hashed as before. A type check (the slice conversions taken
    away) showed which callers pass the `Arc`: the blueprint forms' 2DA
    fields (the appearances, races, phenotypes, packages, and the
    others), Area Properties' lists, and Find's row lists. Lists made in
    the frame stay hashed: the 2DA panel's row choice (made of the open
    table each frame while open), the sound sets filtered by gender and
    type, a variable's offered values, and the short fixed lists.
    Measured (release): the key of 15,000 rows, 113 µs hashed against 8
    ns by address. Test:
    `a_shared_list_is_told_by_its_address_and_held`.
17. **CL9: `mg`'s server options are declared three times**
    (`apps/mg/src/main.rs:375-432`, `439-492`, `733-794`: `serve`,
    `test`, `watch`), and their help texts have drifted (`mg test`'s
    `--env` lacks "may be given more than once"). One declaration
    changes the text of `--help`, which a builder sees. Choices: **a**
    one declaration, `mg serve`'s texts for all three; **b** leave it.
    Answer: `Q17: a` (or `b`)

    **Ruled `Q17: a`.** Done: `serve::ServerArgs`, flattened into
    `serve`, `test`, and `watch`, with `mg serve`'s texts. Test:
    `the_server_options_are_declared_once`.
18. **RN3, the case left out: a mesh with its own alpha 0 that is drawn
    all the same** (static geometry is drawn with the alpha of the first
    mesh of its bucket). The lights' floor counts it now, as it is
    drawn. The sun's map region still leaves it out, so a sun shadow
    that falls on it could be missing. Counting it there too changes 65
    pixels along a sun shadow's edge in the scene made for it (at Fast).
    The change is ready on branch `ar516-q-rn3-bucket-rule`
    (`5b6ffcce4`). Choices: **a** leave the sun's region as it is;
    **b** take the branch.
    Answer: `Q18: a` (or `b`)

    **Ruled `Q18: b`.** Done: `ar516-q-rn3-bucket-rule` (`5b6ffcce4`)
    taken by cherry-pick.

## Not done

- The questions above are answered and done (`ar516-rulings`), but for
  a test command's leftovers on Windows (question 9), which wait on a
  Windows machine (`deferred.md`).
- The full-corpus test run (`MOONGLOW_FULL_CORPUS=1`), and any run on
  Windows or macOS (cross-compiled alone).

## Noticed, not proven

Fixers noticed these by reading. None has a test, and none is a
finding until one does.

- `mg-plugin`: a plugin may be asked twice when the first `set_claim`
  of a job fails on the budget and the plugin catches the error.
- Settings: a field written twice inside a nested struct of `app.ron`
  (the top level is fixed, `b548aa795`).
- `mg_edit::lists::like` gives the default when the field in the file
  is not an integer at all (a `SingleSpawn` kept as text would be
  written as `Byte(0)`).
- `mg pack` fails on any other stray file in the folder that is not a
  resource name (a `.bak`, another tool's temporary). It may be right
  to.
- `fetch.rs`'s comment on `UNKNOWN_SIZE_LIMIT` reads as if a cap on the
  declared size exists (question 7).
- `Walkable::segment` reports the edge, not the placeable, for a walk
  10,000 km long (the same before this review; no area is that large).
- The seed "the last row where none is chosen" is written in five more
  places (`tree.rs:2321`, `outliner.rs:997` and `:1865`,
  `table_view/panels.rs:439`, `nui_view/panels.rs:1186`). None can be
  reached today.
- Problems: a finding's row sets `ringed` only where it is also
  `selected` (`problems.rs`, about line 714), so the accent half of
  its focus ring can never be drawn.
- Plugins: a direct run whose apply fails has its panels marked stale; a
  held run that fails or is called off does not. `reload_resources`
  reaches `cancel_pending_plugin_apply`: harmless today, but a caller
  that reloads while a run is held would roll it back silently.
- Shadows: grass is marked a receiver and is in neither receivers' box;
  blended and water meshes are in both boxes and are never marked.
- In the app tests, a key press that asks for the clipboard is lost
  unless its press and release come in one frame's input
  (`tests/app/common.rs`, `copied_until_rest`).

## The 5.1 review's fixes: what held

- **Held**: no budget was loosened (`BUDGET` 6,944 µs and `MARGIN` 1.25
  are as they were), no assert was removed, every test that opens a GPU
  device takes its hold, and every test file is named in its group. 13
  of the 14 helpers that review made single are still single.
- **Did not hold**: the rollback of a failed command (AR1, fixed);
  `resource_differs` had two new copies (fixed).
- **To know of**: two rows were added to `KNOWN_OVER` since
  (`15a513a81`: an area of 5,000 placeables, one or all selected,
  dragged: 10.5 ms and 13.3 ms at the baseline); the Properties panel's
  dock-width test lost its 400 and 560 widths (`cc909a1e7`); the
  ignored tests grew from 523 to 669, all hand-run tests by design;
  `allow(dead_code)` from 73 to 86 places and `allow(clippy::...)` from
  132 to 170 (this review took two of the first away and added five of
  the second: four `needless_collect` and one `too_many_arguments`,
  each with its reason beside it or as its neighbors have it).

## What a builder can notice

Every change of behavior is a bug's fix. Those that show:

- A creature's challenge rating counts worn items as edited, before a
  save.
- A dropdown finds accented names by the plain letter.
- Shift+F10 in a text field lights a row that Enter runs.
- A dock section's seam stops at the section's own least height, and a
  resize keeps the shares a drag left.
- `mg pack` into the folder it packs works, also after a crash.
- `mg watch --test`: Ctrl+C during a test run ends the watch (question
  14).
- A walkmesh with a face past its vertices, or a short face row, keeps
  its face numbering; the reader's note and the lint say "kept with no
  area".
- A plugin that sets more claims cells than the job's memory budget
  holds gets an error (the plugin API chapter says so).
- A later palette Delete or Update Instances in one session reads the
  areas again (a few milliseconds on 300 areas), nothing being kept.

From the owner's answers to the questions (`ar516-rulings`):

- `mg serve --real-user-dir` serves `<name>.moonglow.mod`, and never
  writes the player's own `<name>.mod` or its backup.
- A small lift set by hand stays at the next move or copy.
- The Traps readout names a locked, trapped door or placeable.
- Save Resource asks (Replace) before it saves over a script open with
  unsaved changes, and closes that script's other tab.
- Script bookmarks move with their lines.
- Page Up and Page Down go by the page in sight in every list, and the
  keys from no row chosen go to the first row (End to the last).
- A Sync refuses a file that its manifest says is larger than 256 MiB.
- The NWSync cache's files take new names, once, by themselves.
- The next Test stops what a test command left running (not on
  Windows yet).
- After a hak save whose changes could not be read back, Update Source
  unpacks the whole hak into its source.
- An option changed in one Moonglow window shows at once in the others
  (each window keeps its own layout).
- `mg test` and `mg watch` show `mg serve`'s help texts for the server
  options.
- A sun shadow falls on a mesh drawn with its own alpha 0 too.

## Limits

- The reviewers read; they did not run. Every fix was proven by a run,
  but a part a reviewer read thinly has findings nobody made. Code that
  has not changed since v5.1.0 was read only where a changed region led
  into it, and parts of what did change were not read at all: each
  reviewer's report says what it read whole, what by the diff, and what
  not. Not read, among others: in `apps/mg`, `cmd_areas`,
  `cmd_import`, `cmd_minimap`, `cmd_find*`, and `verify`; in the
  area view, `bar.rs`, `tools.rs`, the terrain and paint modes, the
  outliner, Area Properties, grass, the minimap, and prefabs, and most
  of `area_view.rs`'s changed lines outside the regions the findings
  name; `script_view.rs`'s compile functions; in `mg-uikit`,
  `dock.rs` and `svg.rs`; in `mg-shader`, `assemble.rs`,
  `layout.rs`, and `reflect.rs`.
- The timing figures are from one machine (the development machine,
  Radeon RX 9070 XT, RADV), with other sessions' work shut out by the
  quiet lock. The noise between two runs of one tree is about 5% at the
  median, and up to 65% on single rows (first frames, worst frames).
- The reviewers' reports and the logs of every run are working files of
  the review (`target/review-logs/`, not in the repository).

[^owner]: The owner's ask of 2026-12-05, relayed by the orchestrating session.
[^commits]: `git log 9e3662c59..0c88a6fb7` on `adversarial-review-5-16`.
[^suites]: `crates/mg-ui/tests`: `frame_perf.rs`, `editor_perf.rs`, `world_perf.rs`, `nui_perf.rs`.
[^tdod-haks]: `MOONGLOW_HAKS=/home/august/Projects/tdod-module/build/hak`.
[^rulings]: The owner's answers of 2026-12-05 to the 18 questions, relayed by the orchestrating session; the work is on `ar516-rulings`, from `ar516-rebased`.
