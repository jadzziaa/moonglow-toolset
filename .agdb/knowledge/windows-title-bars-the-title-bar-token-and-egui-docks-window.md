---
type: Decision
title: "Windows' title bars: the title-bar token and egui_dock's window_style"
description: "Why dialogs' title rows and floating windows' tab bars use title-bar (raised's values), how the floating style reaches egui_dock, and why buttons there hover raised-hover."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-06T04:47:51Z }
touches: [crates/mg-uikit/src/tokens.rs, crates/mg-uikit/src/dock.rs, crates/mg-uikit/src/window.rs, crates/mg-uikit/src/icons.rs, crates/mg-ui/src/lib.rs, vendor/egui_dock/src/widgets/dock_area/show/window_surface.rs]
asks:
  - "Why are floating windows' tab bars a different color from docked ones?"
  - "Where does a floating window's tab bar color come from?"
  - Why does a button on a title bar hover in raised-hover instead of raised?
  - "Can mg-uikit call DockArea::window_style?"
fingerprint: v2-8f51450e81b5a1da
created: 2026-12-06
author: augustaugur
---
## Decided (2026-12-05, a builder's request, ruled "raised step")
- `title-bar` (`Tokens::title_bar`) has `raised`'s values through one shared const (`RAISED` in tokens.rs); the fixture `tokens.css` writes `--title-bar: var(--raised)`. Used for dialogs' title rows (`title_row_with`) and floating windows' tab bars and tabs behind; docked bars, headers, the Top Bar, and the Status Bar keep `bar`.
- Since `raised` is now the bar's own fill, anything hovered on a title bar takes `raised-hover`: `Tokens::on_title_bar()` (title_row_with, tabs.rs `paint_window_bar_button`) and `IconButton::on_title_bar()` (Maximize, Minimize, Pop In in lib.rs).
- The floating style is `mg_uikit::dock::window_style(ui)` (a plain egui_dock `Style`), handed to egui_dock by mg-ui through the vendored eighth patch `DockArea::window_style`. mg-uikit must not call patched API: Moonglow Viewer takes mg-uikit by git tag against unpatched egui_dock.

## Watch out
- egui_dock passes every non-hovered window a faded copy of the main style while a tab is dragged; leaf.rs reads that fade style first, so swapping `self.style` alone made faded windows' bars snap back to `bar`. The patch fades a copy of the window style instead (`fade_dock_style`).
- A tab's own Close (`shell::paint_doc_tab_close`) hovered on a hovered window tab is `raised` on `raised-hover`: a darker square. Left so; no token is lighter than `raised-hover`.
- egui_dock's own minimized window (`minimized_body`) is unreachable in Moonglow (Minimize hides the window, the seventh patch); were it reached, its expand square would take `title-bar` from the window style.
- The fade path (a tab dragged over another window) has no test: a window of one tab drags as a whole, so the scene was ambiguous; it was checked by reading `show/mod.rs` and `leaf.rs`.
- The About harness's docked group bar is the place to measure `bar`; in `blueprint_harness` the floating window covers the main bar's empty end.
