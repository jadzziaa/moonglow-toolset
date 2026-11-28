---
type: Gotcha
title: "Wizard lists' keys (list_keys::ListKeys): egui focus traps"
description: "How the wizards' single-choice lists get arrows, page keys and type-ahead, and the egui focus traps met building it."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-28T20:46:34Z }
touches: [crates/mg-ui/src/list_keys.rs, crates/mg-ui/src/wizards.rs]
asks:
  - "Why do arrow keys not move a wizard's list selection?"
  - How do I give a list one keyboard focus in egui when its rows are buttons?
  - Why is a clicked list not focused or an autofocus lost?
  - Where is the shared list keyboard helper?
fingerprint: v2-0dcaeeb8b77781be
created: 2026-11-28
author: augustaugur
---
ListKeys (mg-ui/src/list_keys.rs) is the one helper for flat single-choice lists (Area Wizard tilesets, Creature Wizard races/classes/factions, Blueprint Wizard item types, Store Wizard stores); type-ahead reuses dialog_view::type_ahead and tree::typed_row. Traps: (1) rows are buttons, each its own focus stop, and egui moves focus among them on arrows; the list is one widget made after the rows with ui.interact(rect, id, Sense::focusable_noninteractive()) plus set_focus_lock_filter(vertical_arrows). (2) That widget is not hovered under the pointer (the row is), so egui's surrender-on-click takes focus from it in the click frame: request_focus AFTER the interact, in end(), not when the row is clicked. (3) A window's first pass is drawn unseen: a one-shot autofocus request is lost; ask every frame until the list has focus, only where nothing else has it. (4) Area Wizard's name field keeps the keyboard on open; Up/Down/PageUp/PageDown in it hand focus to the list (letters never do). (5) Tests: use timed_harness so typed letters fall inside the 1 s type-ahead pause, advance_clock(2.0) for the pause; a first letter moves the choice at once (Windows list-box rule).
