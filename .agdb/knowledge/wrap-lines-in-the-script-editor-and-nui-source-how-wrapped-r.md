---
type: Gotcha
title: Wrap Lines in the script editor and NUI source
description: "How the editors wrap text, count offscreen rows and place the caret and gutter, and what to check after an egui or font change."
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-22T09:39:20Z }
touches: ["crates/mg-ui/src/script_layout.rs:layout", "crates/mg-ui/src/script_layout.rs:Columns", "crates/mg-ui/src/script_layout.rs:LaidOut", crates/mg-ui/src/nui_view/source.rs, "crates/mg-ui/src/commands.rs:wrap_kind"]
asks:
  - How does the script editor wrap long lines?
  - "Why is a wrapped line's caret on the wrong row?"
  - What should I check if line numbers or bands are misplaced after changing egui?
  - Why is resizing a huge script slow with wrap on?
fingerprint: v3-54a4975214ea3ad4.41a67d44d0559271.62f17688ecf560c1/1dad35cbf21b4bc6/63a55e3e2f0d9e7f.214575024c459031.9b1d418e564ac391.cd8c65e65f62d5b3
created: 2026-12-10
author: augustaugur
---
## Counting and drawing rows

* `LaidOut::ensure_rows` needs counts even for lines outside the viewport. `Columns` measures egui's actual glyph positions for one run of printable ASCII in the active font and scale. For single-column lines it follows epaint 0.37's rounded wrap width and break priorities. The first row and the tail each start a new paragraph. Keep pixel offsets throughout the tail.
* On an egui or font change, compare the counts with independently shaped rows. Exercise narrow widths, fractional scales, space, dash and punctuation breaks, edits, very large type and a long real script. Keep `offscreen_counts_agree_with_colored_rows_after_resizing_and_editing`. Combining marks can change breaks when the old row appears to fit. Count controls, non-ASCII, wrapping tabs, very long or ambiguous paragraphs by shaping them.
* `layout` shapes a colored line. Let egui choose its first break, shape that head again, and lay out the rest at the width minus the indent, capped at half the width. Shift the tail right. Give continuation rows an explicit pitch. Clear `ends_with_newline` after `Galley::concat` or the join adds a phantom character. The NUI source uses `LaidOut::text` for the full galley and `first_rows` for its gutter and bands. Its cache uses the width from `set_wrap`.

## Geometry and commands

* Without wrap, `row_starts` is absent and the first row equals the line index. Use `row_y`, `first_row`, `line_rows`, `row_at`, `row_pieces` or `cursor_local_rect`. An edit invalidates starts but keeps unchanged line measurements. Take the width outside the scroll area and reserve the scrollbar's space even when hidden to prevent oscillation.
* `CCursor` equality ignores `prefer_next_row`. At a break, End sets it false, Home true. Keep it across `local`, `global` and `row_cursor`.
* View › Wrap Lines uses the front tab, then the active or only floating script, then an open NUI source. Aurora 8193.37 has no wrap command. Alt+Z types Ω on macOS.
