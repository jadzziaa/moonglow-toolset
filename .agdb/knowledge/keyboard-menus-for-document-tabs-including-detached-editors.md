---
type: Decision
title: "Keyboard menus for document tabs, including detached editors"
description: How a focused title gets its own menu and the Tab Menu command targets the front editor without losing a draft.
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-19T05:19:38Z }
touches: ["crates/mg-ui/src/tabs.rs:focused_tab_menu", "crates/mg-ui/src/tabs.rs:on_tab_button", "crates/mg-uikit/src/menu.rs:keyed_menu"]
asks:
  - Where is the tab context menu drawn?
  - Why take Shift+F10 before panels?
  - Why does Tab Menu bypass leave_text?
fingerprint: v3-427f3074e5c68324.b14fdf190b53b27b.cc524d738c3fd292.9072a13db5b68328
created: 2026-12-19
author: August
---
Both docks turn off the built-in tab popups. on_tab_button draws one keyed kit menu for secondary click, focused title and command alike. On Shift+F10 or Menu check the previous pass's focused title in the same viewport before panels can take that key (notably a conversation in an earlier split). The View command uses front_tab, including from a field. It leaves focus in place until the popup captures it for Escape. The command yields to user and plugin bindings. Requests follow the tab and viewport for at most three root passes. A tab button id describes a slot. No Area can immediately take the same slot, so expiring stale state alone fails. Key the popup and focus return by document and viewport. Also drop state after a missed pass if the same document reopens. Move to New Window runs after the dock is back, using the keyboard anchor or the pointer. Tab dragging stays in egui_dock.
