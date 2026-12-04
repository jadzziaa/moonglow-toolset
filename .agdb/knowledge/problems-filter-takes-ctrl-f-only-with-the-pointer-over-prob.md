---
type: Decision
title: "Problems filter takes Ctrl+F only with the pointer over Problems (problems::takes_find)"
description: "Why Ctrl+F after Verify still goes to a script's Find or a conversation's Search, and how editors defer to the Problems filter box"
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-04T23:13:29Z }
touches: ["crates/mg-ui/src/problems.rs:takes_find", crates/mg-ui/src/dialog_view.rs, crates/mg-ui/src/script_view.rs]
asks:
  - Why does Ctrl+F not go to the Problems filter after Verify?
  - Which editors defer Ctrl+F to the Problems filter?
  - Why does a tooltip break a pointer-over check in egui?
  - "What is problems::takes_find?"
fingerprint: v2-85cd3b5a5a4a8c38
created: 2026-12-04
author: augustaugur
---
Owner's choice (BR57, 5.16.0, option B): the Problems filter box takes Ctrl+F only while Problems holds the keys (palette_view Keys::Problems) AND the pointer is over the Problems panel. filter_bar stores (frame, here) in ctx temp data; problems::takes_find(ctx) reads it for the frame before. Editors drawn before the Bottom Dock that would take Ctrl+F with keys of their own defer when it is true: dialog_view (keys_here after its Search was used: DialogFind), script_view's fallback branch (script tab in front, text without the keyboard), browser.rs Find. dock_reports' 'Ctrl+F: Filter' hint is gated the same way. Gotcha: ui.rect_contains_pointer is false while a tooltip is over the panel (it checks the layer under the pointer), so 'over' uses pointer_hover_pos() inside ui.max_rect(). Option A (adding Problems to a_list_has_the_keys) was not chosen: Verify bringing Problems forward would have taken a script's Ctrl+F. Test: tests/app/problems_filter.rs ctrl_f_after_verify_by_its_menu.
