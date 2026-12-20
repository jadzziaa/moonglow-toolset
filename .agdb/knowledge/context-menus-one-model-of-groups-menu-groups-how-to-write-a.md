---
type: Decision
title: "Context menus: one model of groups (menu_groups), how to write a menu and how tests find its rows"
description: "How every right-click menu is built since 2026-12-08: mg_uikit::menu_groups with eleven groups in one order, mg-ui's menu module (labels, rulings, keyed, row_if), the separator rule, and what tests must know about keyed rows and the menu bar's Edit."
tags: []
status: stable
generated: { by: codex/gpt-6.3-astra, at: 2026-12-19T09:39:36Z }
touches: [crates/mg-uikit/src/menu.rs, crates/mg-ui/src/menu.rs, crates/mg-ui/src/area_view.rs, crates/mg-ui/src/tree.rs, crates/mg-ui/src/palette_view.rs, crates/mg-ui/src/tabs.rs, crates/mg-ui/src/row_copy.rs]
asks:
  - "How do I add a row to a right-click menu, and where does it go in the menu's order?"
  - Why does my test not find the Delete or Focus Selection row of a context menu any more?
  - "Who draws the separators of a context menu, and when does one appear between two groups?"
  - "Where are the owner's context menu rulings (CM-1 to CM-9) switched, and what does each switch change?"
fingerprint: v3-c2a44def73f12795.4e56ec3addfb5701/08faab6cf7a6df47/3f20b22af81b95c2.91d8fb5cd3932b64/e00b72067a45f121/2232091cd04eb7cc.efb766a874a565dc/5bb308d6b1ed24f5/783c8801211b8fad.a96622344ec5a025/88cd7668b2ad0b47/9952b9d3ce3da3b9.4ad25fff89cea09e/3cb890fa142e3da1/4c363aa71c444479.1b30e26c742871ed/e6fab5e61484f5cd/5b49f28e3714e661.98c4a67d73cd9376/6e7e53f18651b60c/1de9d4ed4ec5ac88
created: 2026-12-08
author: augustaugur
---
## Decided (2026-12-08, branch ui-context-menus; docs/context-menus-proposal.md)
- Every right-click menu is built with `mg_uikit::menu_groups(ui, |ui, group| match group { MenuGroup::Open => { … } _ => {} })`. The kit calls the closure once for each group of `MENU_GROUPS` (About, Open, Edit, Kind, Clipboard, New, View, Export, Plugins, Delete, Properties) and draws each group in a child Ui, so the order is the kit's and a group with no rows draws nothing. A menu's code draws no separator between groups (`menu_separator` only inside one group, or in a menu that is not a groups menu, as the script editor's text menu).
- Separators, the kit's rule: one above and below every group of two rows or more, below the About line, and above Plugins, Delete, and Properties; groups of one row run together. The separator ABOVE a group of several rows is placed from what the frame before drew (stored in the Ui's temp data by scope id), because a group's rows are known only once drawn. A menu's first frame is egui's sizing pass, so nothing visible lags; a kittest harness needs two frames (`h.run()`).
- mg-ui `crate::menu`: `labels` (one label for a command in every menu: EDIT, VIEW, EDIT_COPY, MOVE_TO_NEW_WINDOW, …), `rulings` (the owner's rulings as consts), `keyed(ui, label, keys)` (the key at the row's right, never in the label), `row_if` / `keyed_if` (a row that cannot apply is left out, or grayed with ruling CM-4 off), the shared rows and their tooltips (Preview, Find in Palette, Find References), `open_label`, `delete_label`.
- `plugins::menu_commands` draws no separator of its own: call it in the `MenuGroup::Plugins` arm.
- `row_copy::row_menu` / `row_menu_saying` take `own: impl FnMut(&mut Ui, MenuGroup)`: a list's own rows go in their group, Copy and Copy All are the Clipboard group's.
- The rulings' switches: CM-1 is the order of `MENU_GROUPS`; CM-2 `labels::EDIT` and `open_label`; CM-3 `labels::EDIT_COPY`; CM-4 `rulings::LEAVE_OUT_WHAT_CANNOT_APPLY`; CM-5 `NEW_ON_A_ROW`; CM-6 `AREA_CLIPBOARD_ROWS`; CM-7 `CONVERSATION_IN_AURORA_ORDER`; CM-8 `labels::MOVE_TO_NEW_WINDOW`; CM-9 `TILE_SUBMENU_WITH_A_SELECTION`.
- Moonglow draws Move to New Window inside the tab's keyed menu. Once the dock is back, detach_from_menu locates the document again and calls detach_tab. Both docks disable the built-in menu. The detaching patch was removed.

## Watch out
- A keyed row's accessible name is "Label Keys": "Delete Delete", "Focus Selection F", "Cut Ctrl+X". A test that asserts a row is ABSENT by its plain label passes without checking anything; match the keyed name.
- The module tree's and the palette's first row is now "Edit", the menu bar's name too: a test that looks for "Edit" in a popup must wait on a row only the popup has (`module_panel.rs` waits on "Edit Areas Together…").
- In a small window a submenu can cover the row that opened it, and `common::open_submenu` (hover, then click) can click the submenu's row: see the note on submenu clicks.
- Open in Moonglow Viewer stays grayed (not left out) where the Viewer cannot open the file: its tooltip says why, and absent it would look as if no Viewer were installed.
- The submenus and how a test opens one (`common::open_submenu`, the "Name ⏵" label) are in the note "Right-click menus grouped in submenus". Its lists of what is kept at the top and what was left as it was are older than this model: the order of rows is now the groups'.
