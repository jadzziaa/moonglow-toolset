---
type: Decision
title: "Every menu scrolls through mg_uikit::menu_scroll; the menu bar's own keys mark rows, not egui focus"
description: "EM-2: menus taller than the window scroll via the kit's menu_scroll; a source-scan test guards it; Moonglow's menu bar keys need their own reveal"
tags: []
status: stable
generated: { by: codex/gpt-6.3-astra, at: 2026-12-19T09:39:36Z }
touches: [crates/mg-uikit/src/menu.rs, crates/mg-ui/src/commands.rs, crates/mg-ui/tests/app/menu_scroll.rs]
asks:
  - Why is a menu cut off at the bottom of a small window?
  - How do I make a new egui Popup menu scroll?
  - "Why does a test fail with 'menus without the kit's scroll'?"
  - "How does a test find the row the menu bar's keys marked?"
supersedes: [a-context-menu-taller-than-its-window-is-cut-off-at-the-bott]
fingerprint: v3-fa6345e65723973a.704f837139d7cf93/504fe460b398e189/4bb73a4ddad1a790.6c252bf9fded6aa9/e19e4577ed979ee3/7b31a0141444b97b.98c4a67d73cd9376/6e7e53f18651b60c/1de9d4ed4ec5ac88
created: 2026-12-09
author: augustaugur
---
Ruling EM-2 A (2026-12-09). mg_uikit::menu_scroll wraps a menu's rows: unwrapped while they fit (pixel-identical), a ScrollArea as high as the window less the frame once a frame measured them taller (a temp flag under the Ui's scope_id, then request_discard). Popup::show_menu (trait mg_uikit::PopupMenu) is popup.show through it; every app menu uses it, the menu bar's MenuButton closure calls menu_scroll, both docks disable the built-in context menu and draw the document menu through the kit. tests/app/menu_scroll.rs scans mg-ui and mg-uikit sources: an opener (Popup::menu, context_menu, from_response, MenuButton, SubMenu, .context_menu(|, .menu_button() needs show_menu or menu_scroll within 2 lines above to 40 below.

Gotchas: (1) egui keeps hidden rows focusable (focusable_widgets_in_layer has no clip test), so egui's menu keys work; menu_scroll scrolls to the focused row only when focus changes. (2) The menu bar does NOT use egui focus: commands::MenuKeys marks a row (Button::selected, but add_entry's widget loses the accesskit selected state), so row() scrolls the cursor rect when MenuKeys.reveal, and Moonglow::menu_marked_row exposes the rect for tests (tests/app common::chosen_row). (3) A popup's first frame is its sizing pass: menu_scroll resets the offset to 0 there, else a reopened menu keeps its old scroll. (4) A CloseOnClick menu closes on a click on its scroll bar: menu_scroll removes egui's press_started_while_open flag (popup id = layer id) when the bar (scroll id.with(1)) was clicked. A submenu closes on any click inside it (SubMenu::show's clicked_inside), which cannot be undone from its content: left as egui has it. (5) At 420x320 a right-clicked menu is pushed up, so the pointer may rest on a submenu entry and open it; tests hover the first row before using keys. (6) In codemode, edit() is async: unawaited edits to one file race and some are lost.
