---
type: Decision
title: "Keyboard menus for document tabs, including detached editors"
description: How a title keeps its keyboard menu when the tab moves and the Tab Menu command reaches the right editor without losing drafts.
tags: []
status: stable
generated: { by: codex/gpt-6.3-astra, at: 2026-12-19T09:39:37Z }
touches: ["crates/mg-ui/src/tabs.rs:menu_title", "crates/mg-ui/src/tabs.rs:on_tab_button", "crates/mg-uikit/src/menu.rs:keyed_menu", "crates/mg-ui/src/tabs.rs:ask_tab_menu", "crates/mg-ui/src/keys.rs:consume_in_window"]
asks:
  - Why does Shift+F10 target the wrong tab after Move to New Window or Close Others?
  - Where does a custom Menu binding win over a title?
  - Why does Tab Menu bypass leave_text?
  - How does Tab Menu restore a minimized desktop editor?
fingerprint: v3-b76e8247bd2a4b6f.a35cbf323ac86923.3192ecb8b86a5230.567e09a60d27023c.b722901461148910.5fbcb612e4cf7fa4
created: 2026-12-19
author: August
---
Both docks turn off built-in tab popups. on_tab_button draws one keyed kit menu for secondary click, focused title and command alike. Identify the previous pass’s focused title in this viewport before panel lists can take the key (including a conversation in an earlier split). Give configured commands first say on Menu and Shift+F10, then consume any remaining menu key on that title. Reordering alone fails because window shortcuts protect plain keys whenever any widget has focus. Exempt only the focused title’s menu key, leaving fields and unrelated keys alone. The View command uses front_tab, even from a field. It leaves focus in place until the popup captures it for Escape. For a desktop host use desktop.focus to restore and focus it. A Focus command alone leaves a minimized window hidden. Requests follow the tab and viewport for up to three root passes.

A title id describes a slot. No Area can immediately inherit a closed tab's slot, so key the popup and focus state by document and viewport and expire it after a missed pass. This alone does not cover a document that moves. In [Module Properties, start, hello], moving start to a new window leaves hello in its old slot. Returning focus to that id lets Shift+F10 Close close hello. Close Others can also change the surviving title's slot. If focus was on the menu owner, return it to the owner's current response id and record the focused title after that return. Keep the original widget id for a field or editor. The doc_tabs regression checks both focus and what the next Close actually closes.

Move to New Window runs after the dock is back, using the keyboard anchor or the pointer. Tab dragging stays in egui_dock.
