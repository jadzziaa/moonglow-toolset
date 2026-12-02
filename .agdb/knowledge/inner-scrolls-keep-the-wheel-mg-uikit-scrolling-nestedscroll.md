---
type: Decision
title: "Inner scrolls keep the wheel: mg_uikit::scrolling::NestedScroll"
description: "How a list inside a form page keeps the mouse wheel at its end (egui 0.37 chains it to the outer scroll), the short-list rule, and the sweep test that holds every form host to it."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-02T21:02:12Z }
touches: [crates/mg-uikit/src/scrolling.rs, crates/mg-uikit/src/controls.rs, crates/mg-ui/src/form_pages.rs]
asks:
  - Why does the page scroll when I wheel past the end of a list?
  - How do I stop a nested ScrollArea passing the wheel to its parent?
  - What is show_nested?
  - Why does a short list not take the wheel?
fingerprint: v2-652a816541c06c62
created: 2026-12-02
author: augustaugur
---
egui 0.37's ScrollArea clears InputState::smooth_scroll_delta only on the axis where it moved (scroll_area.rs ~1366, scroll_physics wheel returns not-consumed at the bound), and the outer ScrollArea reads the delta at its END, after its contents ran; so an inner list at its end hands the rest of the wheel to the page. Fix (owner's rulings 2026-12-02): mg_uikit::scrolling::NestedScroll::show_nested / show_rows_nested and mg_uikit::show_rows_nested call keep_wheel after the inner area: where ui.rect_contains_pointer(out.inner_rect) (layer and clip aware) and content_size exceeds the view on an axis, zero smooth_scroll_delta on that axis. A list whose rows all fit (nothing to scroll) passes the wheel on ('wheel: short lists pass it to the page'). Every list host in blueprint/, module_props, area_props, area_grass, widgets::var_body uses it; form_pages' unit test every_scroll_inside_a_form_s_pages_keeps_the_wheel reads the sources and fails naming file:line for a bare .show( / show_rows( after ScrollArea:: (the page's own scroll in blueprint::form_ui is exempt). The wizards', Tile Properties' and Options' inner lists use it too (the dialogs' page scrolls wizards.rs ui, script_wizard page, store_wizard window, tile_select panel, options ui are the outer ones). The module tree's Areas well still chains at its ends on purpose (02-main-window).
