---
type: Decision
title: "Plugin panels as Properties pages (issue 63-2): names, driver, Cancel"
description: "How a [panel] with place = \"properties\" becomes a Properties page: interned &'static page names with collision suffixes, the shared panels_frame driver keyed by PanelOf, ctx.open injection, and why the window's Cancel leaves the plugin's step."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-06T21:44:14Z }
touches: [crates/mg-ui/src/plugin_pages.rs, crates/mg-ui/src/plugin_kinds.rs, crates/mg-plugin/src/manifest.rs, "crates/mg-ui/src/properties_panel.rs:builtin_icon"]
asks:
  - "Why are plugin page names leaked as &'static str?"
  - "Why does a plugin page's title get the plugin name in parentheses?"
  - "Why does Cancel in a Properties window not undo a plugin page's command?"
  - Where are plugin Properties pages rendered and pruned?
fingerprint: v2-f46614fb6f3e818a
created: 2026-12-06
author: augustaugur
---
Owner's ruling 63-2: A (2026-12-06). [panel] place = "dock"|"properties", for = object kinds (Object/Placed/Blueprint targets only; area/tile/resource refused; `for` without place=properties is an ERROR, not a note, as [event] refuses a for it cannot use). API 0.15 gate in Manifest::parse after kind_0_6 (kind_0_6 does not know the api).

Names: every form keys pages by &'static str (page_ui dispatch, panel_pages, blueprint_pages, open_tabs, PageScroll), so plugin_pages::intern leaks each distinct title once (global set). A title equal to a page of the form, to any built-in page name (properties_panel::builtin_icon is the list), or to an earlier plugin page gets " (<plugin name>)" (then ", <panel id>"); otherwise dispatch by name would reach the wrong page. page_icon gives Icon::Plugin only for interned names that are not built in.

Driver: pages are not dock tabs, so the page's draw only creates/marks its state (Plugins::pages, key (plugin, panel, Vec<Selected> shown), drawn_in = pass); panels_frame (runs before drawing) runs only pages drawn in the pass before (PageState::shown); a page out of sight keeps its state PAGE_KEPT (30 s) so it redraws its last content at once (pruning after one pass re-ran it and collapsed it to "Drawing…" on every scroll into sight); held items (path deeper than one Step::Item) get no page, since selected_at would name the holder; then panel_due/start_panel serve panes and pages via PanelOf. A page is always refresh-on-edits. under_way counts a page that is stale (first render pending), or settle tests flake. One-scroll pages out of sight are not drawn, so they do not render.

ctx.open: start_panel and the commands use page_selection/page_open (selected = shown, open = first, together = all if several) instead of plugin_selection/plugin_open: in the Right Dock the front tab is the area. Action::RunPluginCommand got `open`.

Cancel: form_ui lets non-Apply actions through (look_only and the several-objects filter only touch Apply), so RunPluginCommand survives; but a window's Cancel restores only fields noted from the window's own Apply actions (note_changes/cancel_command), and the plugin's edits land later as a job. Decided: the plugin step is its own Undo step and Cancel leaves it (documented in 05 and 16; tested in plugin_pages.rs).
