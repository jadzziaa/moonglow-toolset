---
type: Gotcha
title: "What a thread found, taken in after the panels are drawn, needs a frame of its own"
description: "Why a window at rest can show a stale panel: work taken in late in a frame must ask for the next one, and settle is right to end without it."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-30T23:05:26Z }
touches: ["crates/mg-ui/src/table_view.rs:take_look"]
asks:
  - Why does the Cell panel say No description while the header says 1 cell is wrong?
  - "settle ended but the window shows what was before a thread's result"
  - Why did a_hak_s_folder_s_family_and_moonglow_s_spells_describe_tables fail under load?
  - "Does a thread's result taken in need request_repaint?"
fingerprint: v2-d05400c27f1d058c
created: 2026-11-30
author: augustaugur
---
The docks (docked tables) and a floating table window's panes are drawn before `table_view::follow_looks` / `describe` take in the description's look, so the frame that takes it in has drawn the panel without it. `under_way` is then None and nothing asks for a frame: the app waits for the next input, a test's `settle` ends on the stale frame. Not a fault of `settle`: the fix is `request_repaint` in `take_look` where the description changed. Two traps in reproducing it: `describe` starts another look in the same frame where a second has passed (kittest's clock moves 0.25 s a step), which hides it; and the references panels (table, talk) do not have it, their spinner asking for the frame. Not a file's time nor a watch: the look lists the folder and reads the descriptions each time.
