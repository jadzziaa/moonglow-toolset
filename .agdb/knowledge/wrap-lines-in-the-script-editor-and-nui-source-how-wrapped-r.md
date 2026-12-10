---
type: Gotcha
title: "Wrap Lines in the script editor and NUI source: how wrapped rows are laid out and placed"
description: "How BR98's View › Wrap Lines wraps the virtualized script editor (script_layout::LaidOut) and the NUI source TextEdit, and the traps: row_starts, prefer_next_row, the wrap width outside the scroll area, the resize cost."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-10T02:59:33Z }
touches: ["crates/mg-ui/src/script_layout.rs:wrapped", "crates/mg-ui/src/script_layout.rs:LaidOut", crates/mg-ui/src/nui_view/source.rs, "crates/mg-ui/src/commands.rs:wrap_kind"]
asks:
  - How does the script editor wrap long lines?
  - "Why is a wrapped line's caret on the wrong row?"
  - Why does a line number or band land on the wrong row with Wrap Lines?
  - Why is resizing a huge script slow with wrap on?
fingerprint: v2-26409a0f59815ebd
created: 2026-12-10
author: augustaugur
---
- Without wrap, nothing changes: `LaidOut::row_starts` stays `None` and `first_row(line) == line`, so `row_y`, the visible range and the height are as before. Any new geometry must go through `row_y`/`first_row`/`line_rows`/`row_at`/`row_pieces`/`cursor_local_rect`, never `line * row_height` or `galley.rows.first()` (the old one-row assumption: `name_at`, the error wave and the page keys all had it).
- A wrapped line is ONE galley (`script_layout::wrapped`): the first row as egui breaks it at the width (`job.wrap.max_width`), the rest laid out at width minus the indent (capped at half the width) and shifted right, then `Galley::concat` with every row's `ends_with_newline` set false (concat sets it on each part's last row, which would add a phantom character). Rows after the first need `format.line_height = Some(pitch)`; `first_row_min_height` covers only row 0.
- With wrap every line is shaped (`ensure_rows`), to know the rows before each line; an edit sets `row_starts = None` and the next `ensure_rows` reuses the unchanged lines' galleys. A width change re-lays every line out: on nwscript.nss (13,869 lines) switching on took 87 ms and each frame the width changes about 90-100 ms (`editor_perf`). If that ever matters: keep the old galleys while the width is being dragged.
- `CCursor` equality ignores `prefer_next_row`, but the caret's row at a wrap break depends on it: End gives `prefer_next_row: false` (end of the row), Home and a row's start `true`. `LaidOut::local`/`global`/`row_cursor` carry it between text and line coordinates; `CCursor::new` (false) everywhere else draws a cursor at a break at the end of the upper row, which is fine.
- The wrap width is taken OUTSIDE the ScrollArea, less `spacing.scroll.allocated_width()` (Moonglow's scroll bars are solid): inside, the bar appearing would narrow the text, re-wrap it, change its height and oscillate. A wrapped editor uses `ScrollArea::vertical`.
- The NUI source is egui's TextEdit over `LaidOut::text` (the line galleys concatenated), so egui does its cursor keys; but its gutter, band and screen-reader line read rows as lines: they go through `script_layout::first_rows(galley)`. The kept galley's key includes the wrap width.
- View › Wrap Lines picks the kind by `front_tab()`; a floating script nobody clicked is not the front tab, so it falls back to `script_in_front` (last typed in, or the only one open), then to an open NUI source.
- Aurora (8193.37) has no wrap option anywhere; its long lines scroll sideways. No default key: Alt+Z types Ω on macOS in the text.
