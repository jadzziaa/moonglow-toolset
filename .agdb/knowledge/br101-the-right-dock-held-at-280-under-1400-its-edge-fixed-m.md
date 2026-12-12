---
type: Gotcha
title: "BR101: the Right Dock held at 280 under 1400, its edge fixed (M3 T14), now dragged in every window"
description: "Why the Right Dock could not be widened in a window under 1400 points from 5.0.0 to BR101, and what right_dock, right_reserved and the edge seam do now."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-12T18:25:21Z }
touches: ["crates/mg-ui/src/shell.rs:right_dock", "crates/mg-ui/src/shell.rs:right_reserved", crates/mg-uikit/src/shell.rs]
asks:
  - "why can't I widen the right pane or the palette"
  - is the Right Dock resizable in a narrow window under 1400
  - which commit made the Right Dock a fixed 280
  - long blueprint names cut off in the palette
fingerprint: v2-2575069bb2d46033
created: 2026-12-12
author: August
---
- Cause: d6b04e1f2 (M3 T14, the shell yields by the window's width; first in v5.0.0), tightened by 8b9a14d2f, made `right_dock` draw the dock with `exact_size(least)` and `resizable(false)` whenever `Yields::right_dock_narrow` (window < 1400 points), and published no `RightEdge`, so the edge seam was dead too. A 1920 screen at 150% is 1280 points: an ordinary builder's window. The builder saw Palette, Properties and Preview stuck at 280 with names cut.
- Probe at 4bbe441a9: from 1400 up the edge drags to two fifths of the window; under 1400 it stays at 280 from inside or outside the edge.
- Fix (BR101): the panel is resizable in every window, drawn at `chosen_size(kept_right_width, right_layout_width)` clamped to the range (280 .. min(two fifths, room - EDITOR_LEAST)); `right_layout_width` still gives 280 under 1400 until a drag. `right_reserved` lost its narrow early return so the Left Dock leaves the same room. The narrow window shares `Settings::right_dock_width` with windows from 1400 (pre-T14 behavior); no separate narrow width was added.
- `right_dock_narrow` still means the one tab bar (`right_dock_tabbed`), the narrow `arrange`, `keep_front`'s folded front and no area drop.
- Long names: the palette list truncates rows (TextWrapMode::Truncate) and the row's tooltip shows the name whole with its ResRef; horizontal scroll was not added (the module tree has ScrollArea::both).
- Tests: right_dock::a_narrow_window_s_right_dock_is_dragged; screens.rs shell_right_dock_narrow_dragged (before/after pictures).
