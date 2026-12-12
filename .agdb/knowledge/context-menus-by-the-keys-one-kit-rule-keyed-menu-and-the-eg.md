---
type: Decision
title: "Context menus by the keys: one kit rule (keyed_menu), and the egui pitfalls it works around"
description: "How Shift+F10 and the Menu key open every context menu through mg_uikit::keyed_menu, how lists that keep the keys as a pane ask for it, and the egui multi-pass, focus and kittest traps found building it."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-12T13:16:18Z }
touches: ["crates/mg-uikit/src/menu.rs:keyed_menu", "crates/mg-ui/src/palette_view.rs:ask_menu", crates/mg-uikit/src/gallery.rs, "crates/mg-ui/src/area_view.rs:menu_key"]
asks:
  - How do I open a context menu from the keyboard in Moonglow?
  - Why does my popup close in the second pass of a frame?
  - "Does egui have a Menu key, and does Shift+F10 match F10?"
  - "Why does in_menu match the menu bar's buttons in a kittest?"
fingerprint: v2-63abdd22a9e903a4
created: 2026-12-12
author: August
---
Rule (2026-12-12, branch menus-by-keyboard): every context menu goes through mg_uikit's context_menu / context_menu_keyed(resp, keyed: bool) / context_menu_keyed_at(resp, Option<Pos2>) / context_menu_id(resp, id) / keyed_menu(popup, resp, secondary, keyed, add). They open on the menu key when the response has focus (or when the caller says keyed), under the row's left-bottom or at the point given, focus the menu's first enabled row, and on Escape or a chosen row give focus back to what had it. A sweep (menu_groups::every_context_menu_goes_through_the_kit_s_rule) refuses Popup::context_menu( and .context_menu(| in mg-ui/src; menu_scroll's sweep accepts keyed_menu.

Lists that keep the keys as a pane (palette_view::Keys) do not have egui focus on a row: palette_view::ask_menu(ctx, list) takes the key and stores (Keys, pass); menu_asked(ctx, list) consumes it, valid only for 3 passes (else a key pressed elsewhere opens a menu later out of the blue). FlatList::menu_asked, ListKeys::menu() and GalleryGrid's CellState.menu (pending (at, pass) under id.with("menu"), the cell scrolled into sight first) are the same idea. They swallow the key even where a row has no menu.

egui facts: Key::Menu exists (0.37). consume_key(NONE, F10) also matches Shift+F10; the keymap's is() uses matches_exact. Sense::click()/drag() include FOCUSABLE, Sense::CLICK alone does not (so the Areas grip and a floating title bar are pointer-only). egui drops focus at the start of a frame in which Escape is pressed, so focus is given back on the next frame.

Pitfall: a frame may run several passes (sizing/discard). The key is consumed in pass 1, but the call that shows the popup must still run in pass 2, or egui closes it. A guard like !shift around a tile menu closed the keyed menu (Shift+F10 holds Shift); the guard became !(shift && secondary_clicked).

Area view: the gate is active_tab == Tab::Area and !has_arrows (keys_are(Area) is never true; shown_area is false while drawing because the view is out of area_views). With nothing selected, the key opens the ground's menu at the view's middle, tile rows included even if an object stands there.

Tests: in kittest in_menu(n) is true for the menu bar's buttons too (in_group stops at a Menu and the bar has no MenuBar role); exclude nodes with a 'Top Bar'-labeled ancestor. Hold Shift across frames (ModifiersChanged, press, run_steps(4), release) or the Shift+F10 test hides multi-pass bugs.
