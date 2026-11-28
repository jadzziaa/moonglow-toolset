---
type: Decision
title: "Minimized floating windows are hidden surfaces, not removed ones; egui_dock keeps no window rect"
description: "Why a minimized window is a hidden flag on the vendored egui_dock's WindowState, how it is restored and kept, and where a window's place really comes from."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-28T09:40:06Z }
touches: [vendor/egui_dock/src/dock_state/window_state.rs, "crates/mg-ui/src/lib.rs:minimize_window", "crates/mg-ui/src/shell.rs:chip_fold", crates/mg-ui/src/open_tabs.rs]
asks:
  - how does minimizing a floating window work in Moonglow
  - why is a minimized window still in the dock state
  - "where does a floating window's rect come from, WindowState::rect is NOTHING"
  - "how do the Status Bar's minimized window chips fold"
fingerprint: v2-1f108d25511f9e7c
created: 2026-11-28
author: augustaugur
---
Minimize (2026-11-28, the owner's rulings A/A/A) hides a window with the vendored egui_dock's seventh patch, WindowState::set_hidden: DockArea::show skips a hidden surface, but its tabs stay in the dock state, so find_tab, the open-tabs record, editor state and every tab's look (doc_tabs) keep working. Removing the surface was ruled out for that reason. Restore paths: the chip, show_tab, OpenTab of a tab in the window (and a script joining the scripts' window), Reset Layout, and a per-frame net in Moonglow's dock frame that restores a window whose leaf has the dock's focus (the tab keys). Hidden leaves keep stale rects in iter_leaves(); hit-tests use tab_buttons and window layers drawn this frame, so they skip hidden windows. WindowState::rect() is always Rect::NOTHING in Moonglow's use: a window's place is its leaves' rects (window_panes), which is what the record writes. Status Bar: the chips sit at the right end of the middle; the line is given its room first but the fold chip (+N) is reserved from both the line and the right-hand items (counts, an error's need), so a minimized window is never out of reach; chip_fold: words, then icons, then the first k icons and +N (a +N wider than an icon means fewer icons). The record field is Pane.minimized (skipped when false).
