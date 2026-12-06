---
type: Fact
title: "A held menu (Popup::from_response) needs the kit's menu rows and a justified layout"
description: "Why the area header's held menus (Shadows, Grid, Walkmesh, held_menu in area_view.rs) had their marks flush with the popover's edge and were narrower than their button, and what a menu made with Popup::from_response plus mg_uikit::menu_style must use."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-06T14:50:06Z }
touches: [crates/mg-ui/src/area_view.rs, crates/mg-ui/src/area_view/header.rs, crates/mg-uikit/src/menu.rs]
asks:
  - Why are check boxes flush with the left edge of a menu popover?
  - "Why are rows in a Popup::from_response menu narrower than the menu?"
  - "Which widgets go in a popover styled with mg_uikit::menu_style?"
  - How is a held or right-click menu made as wide as its button?
fingerprint: v2-9b24dc3a7da0affe
created: 2026-12-06
author: augustaugur
---
## Decided
- mg_uikit::menu_style gives a popover no side margin (MENU_MARGIN 0,4) so a row's fill reaches the edges: everything in such a menu must carry its own: buttons (button padding), menu_check, menu_radio / menu_radio_choice, menu_heading, menu_note, menu_separator, menu_form for a form's row. egui's ui.check_box, radio_value, label, separator put their marks at the edge (the owner's report on 5.19.0, Grid's Subdivide).
- egui::Popup::menu sets Layout::top_down_justified; Popup::from_response does not. held_menu sets it, or rows are only as wide as their words (a lit row stops short, and the menu can be narrower than its button).
- Each held menu calls ui.set_min_width(button width) first, as a dropdown is at least its button's width.
## Watch out
- A scan for this fault: grep for menu_style / context_menu / Popup::menu / menu_button and plain check_box, radio, label or separator in the 40 lines after; in December 2026 only the three held menus and one separator in dialog_view had it.
