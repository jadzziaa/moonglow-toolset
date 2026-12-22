---
type: Report
title: Adversarial review of Moonglow 5.34.0
description: 'Reproduced failures in saves, exports, and previews, measured editor costs, and checks retained after test consolidation.'
tags: [review, data-loss, performance, testing, manual]
generated: { by: codex/gpt-6.3-astra, at: 2026-12-22T14:22:24Z }
sources:
  - id: code
    resource: git log c9912ba2a..0b45320bb
    title: 'Review changes since 5.34.0, including the examples, manual, and regression tests'
  - id: cases
    resource: 'git:crates/mg-module/src, crates/mg-ui/tests/app, crates/mg-render/src, and crates/mg-corpus-tests/tests'
    title: 'Save conflicts, recovery, export, editor state, and rendering checks'
  - id: measurements
    resource: 'Local Linux runs on 2026-12-22, with the same game data and exclusive timing lock'
    title: 'Editor measurements, file comparisons, and test timings'
  - id: previous
    resource: adversarial-review-5-16.md
    title: 'Previous workspace review'
---

# Adversarial review of Moonglow 5.34.0

We started at `c9912ba2a`, after the 5.34.0 release. We changed files,
selections, and project claims while the editor waited for an answer or
finished a job. Then we checked the saved bytes, the next action, and
what the editor showed.

## Where edits could disappear

| Situation | Reproduction and result |
| --- | --- |
| Folder or nasher save | Change a second spelling of a file name, then save an unrelated edit. A save could delete the new copy or replace its contents. It now checks each spelling before it writes. |
| Overlapping saves | Two writers used the same temporary name. Each save, backup, and attachment now owns its staging file. Two successful replacements still leave the last complete version. |
| A hak changes outside the editor | Replace the file with another of the same length and timestamp. Save now detects the new file identity. After truncation, use **Save As** elsewhere if the resources are available. |
| Changes during a hak save | Edit an entry while the write runs. An unchanged list of names no longer marks the newer edit clean. An open hak editor also guards against conflicting plugin, Undo, and **Tidy Up** writes. |
| Save and close | Edit a script and save or close in the same frame. The editor stores the text first. A failed save stops the next action. A retry keeps the chosen destination. |
| Recovery | Choose **Later** and reopen the same module. The recovery copy survives. A failed autosave gets another attempt. |
| Blueprint deletion | Change a project claim while either delete dialog is open. Both dialogs updated the count from two instances to three and back. A click queued against the old count left the blueprint intact. |
| Group export | Create a file after the overwrite question opens. Both **Replace** and **Skip Those** leave the new file alone. A conflict in the middle of a hak extraction no longer stops the remaining files. |

For a separate race check, four writers competed for each of 1,000 new
names. Exactly one writer won each name. All contents matched a complete
input and no temporary files remained. File exports that skip the overwrite
question, including **To Scratch**, refuse a read-only file or symbolic
link. If two names
refer to the same file through hard links, only the exported name changes.

Overwrite approval applies to names. The hak editor cannot detect
an in-place write that restores the original length and modification
time. Another process can still write between the last
check and the rename. A group of files does not commit as one transaction.

## Other failures and shared code

- **Tables and scripts.** A private server read the names and values of
  edited 2DA columns, including quoted names and blank cells. Talk table
  patches now use each input's language. We reimported the results and
  compared 61 table outputs byte for byte. The shared float writer matched
  both previous rounding rules on 802,538 values each. In NUI Creator,
  the script in the module and the text in the background tab now
  agree after an insertion and after each **Undo**. A failed edit leaves
  the editor alone.
- **Resource layers.** An unreadable hak no longer hides the haks that
  follow it. Refresh keeps layer order. The module tree, choices in
  Properties, and transition lists now reuse unchanged data. The checks
  include unsaved edits to area order, tags, and waypoints.
- **Builds and servers.** The compiler shares one ordered set of workers.
  Cancel stops at script, pass, and transfer boundaries and reports completed
  writes. A Linux test killed the CLI after a restart and verified that its
  private test server stopped too. NWSync cleanup now keeps data and haks
  that a recently used manifest still needs.
- **Areas and tilesets.** Rotation stops at the available tiles in a
  truncated area. Sparse fills check occupied tiles. Tileset edits
  preserve mixed line endings through **Undo** and **Redo**.
- **Rendering.** A door that finished its animation out of view used to
  return in its opening pose. The corrected frame matched the door that
  stayed in view. All 397 comparison pictures in the renderer suite
  stayed identical. All 42 shader conversions produced identical words,
  inputs, and outputs.
- **Memory.** A 4,096 × 4,096 resize now uses 80 KiB for its five-channel
  input buffer, down from 320 MiB. This measures one buffer. The renderer
  also borrows texture levels and shares pipeline setup.
- **Editor text.** We reviewed ordinary, custom, and disabled tooltips,
  command hints, remapped shortcuts, and accessible descriptions. A source
  scan counted 13,837 words in multiword hints and related strings before
  the pass and 11,756 after it. Shared strings can serve several
  controls. File names and other variable text come from the open project.
- **Shared descriptions.** The 61 built-in checks in **Options › Verify**
  get their descriptions from `mg-module`, outside the UI scan. We cut
  the descriptions from 1,372 words to 558. We hovered over each box
  and compared its tip with `mg checks`. The command kept the same
  IDs, groups, order, and JSON fields.
- **Command hints.** Both focus events in NUI Creator used to say
  that the field could gain or lose focus. Each now explains when it
  runs. Disabled tile commands say what to do first. We compared
  12 command states in the toolbar and its compact menu, including
  shortcuts we reassigned or removed.
- **Manual.** The [manual](manual/README.md) went from 262,651 to
  211,178 words across the contents and all 18 chapters. We kept the
  original heading anchors, link targets, image, and all 121 fenced
  examples. The [command reference](manual/11-command-line.md) covers
  all 89 commands and subcommands and all 208 long options in the
  packaged tool's help.
- **Manual viewer.** The viewer joined words in 63 link labels that
  spanned lines in the source. We put each label on one line, checked
  the displayed text of all 647 links, and followed three affected
  links to their headings. We also compared the 19 pages at 18 scroll
  and window positions each. Visible text and its placement matched
  with accessibility on and off.

## Where time went

We ran optimized builds on the same Linux machine under the
[quiet lock](locks.md). The table gives the first wrap and the median
times for repeated operations. The manual measurement includes layout
and tessellation after the first draw, with accessibility off. The table
conversions measure work in memory. File I/O adds to those times.

| Operation | 5.34.0 | After review |
| --- | ---: | ---: |
| Turn on line wrap in a 13,868-line script for the first time | 187 ms | 3.76 ms |
| Resize that wrapped editor near 600 pixels wide | 151 ms | 2.46 ms |
| Refresh a filtered tree of 25,501 resources after a script edit | 21.69 ms | 0.58 ms |
| Change a door link on **Area Transition** in a 300-area module | 3.59 ms | 1.26 ms |
| Show **Project Variables** for 2,000 objects with 48,000 choices | 7.39 ms | 0.50 ms |
| Reorder 5,000 selected objects with plugin previews on | 35.03 ms | 5.78 ms |
| Draw the **Modules** chapter again at the same width | 10.49 ms | 0.62 ms |
| Convert an English talk table with 112,228 rows to CSV | 526 ms | 13.12 ms |
| Convert the same table to JSON | 541 ms | 26.31 ms |
| Check 20,000 generated rows and remove 9,999 unused ones | 66.46 ms | 1.14 ms |

The script editor measures visible rows first. In a separate scroll test
the first frames that reached new text took longer. Median time rose
from 0.83 to 1.68 ms. Once the layout settled it fell from 0.62 to
0.58 ms. All 1,664,280 line counts matched across font sizes, scales,
and widths. Unicode text still uses full layout where the faster width
calculation cannot reproduce it.

The Appearance Gallery test used 17,100 rows when run alone and
30,000 after the table tests. The two runs now share the setup.
At 3440 × 1400 both scrolled through 30,000 rows in 58 frames.
With that setup, six paired runs gave median frame times of 1.50 ms
on 5.34.0 and 1.46 ms after review. Individual frames sometimes took
more than the 6.94 ms budget on both builds.

## Which tests changed

We combined checks that shared setup. We removed waits and duplicate cases.

- We reduced the hak close tests from 559 to 391 paths. The original
  set included 70 repeats and 110 paths that could never reach the
  save failure they claimed to test. The new tests also check **Cancel** and **Discard**
  in 12 more cases after a failed save.
- The UI kit tests skip 27 repeated setups. The editor checks dialog
  layout and button emphasis in the same window. It still exercises
  disabled controls, actual clicks, keyboard commands, and all 120
  sampled control placements.
- Eight interaction tests and 12 visual tests share setup for areas,
  properties, menus, and the palette. Each still opens its own window.
  Placed sounds use the same random stream as the brush. With those
  sounds off and a fixed seed in the paint test, all 47 pictures from
  these tests matched outside the log timestamps.
- The renderer starts eight fewer GPU devices. The ripple checks still
  take 505 pictures. The transparency checks kept all 4,534 reference
  files and eight verdict reports. A blocked corridor test now sets a
  nearby goal across the seam so the server cannot choose a longer
  detour. The walkmeshes and acceptance checks stayed the same.
- File watchers now wait for the first scan. Scripted NWSync retries
  skip the delays between attempts. The same 26 tests took 0.38–0.40 seconds
  with four threads, down from 4.29–4.33 seconds.
- In a separate run on Linux, the UI test executable took 161.55 seconds
  on `f11e94dfb`, down from 209.85 on `c9912ba2a`. We ran both versions
  under the quiet lock with one test thread and no game data. These
  times exclude compilation. Hosted runners use different hardware
  and run tests in parallel.

In `apps` and `crates` we added 12,669 lines and removed 13,474.
That leaves 805 fewer lines. Test directories shrank by 1,369 lines.
Source files also contain unit tests. New checks cover data loss,
recovery, malformed inputs, and visible regressions.

We looked for pairs of matching Rust blocks of at least 145 characters.
The scan skipped blank lines and line comments. At eight lines or more
in source directories, the count fell from 131 pairs to 90. At 20 lines
or more in test directories, it fell from 38 to 10.

## Checks

On `b04878ae2`, 7,048 workspace tests, 299 full corpus tests, and
28 documentation tests passed. The same 90, eight, and two tests
remained ignored. All 108 shader programs in the game and hak check
compiled. We also checked five Clippy configurations, formatting,
documentation links, and both application builds.

The last pass covered descriptions that come from helpers, the tile
commands, and the gallery benchmark. We moved the capitalization test
with its shared helper and kept its checks for empty and Unicode text.
