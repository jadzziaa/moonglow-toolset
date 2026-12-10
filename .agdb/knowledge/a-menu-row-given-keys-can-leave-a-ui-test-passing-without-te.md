---
type: Gotcha
title: A menu row given keys can leave a UI test passing without testing it
description: "Why a UI test can stay green after a context menu row gets keys at its right, and how to write the check"
tags: [ui-tests]
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-08T22:02:54Z }
touches: [crates/mg-ui/tests/app/common.rs, crates/mg-ui/src/menu.rs]
asks:
  - Why does a test still pass after a menu row got a keyboard shortcut?
  - How do I assert that a context menu row is absent?
  - Why did get_all_by_label last click a toolbar button instead of the menu row?
fingerprint: v2-0a891188a3a3f071
created: 2026-12-08
author: augustaugur
---
A row drawn with `menu::keyed` has the accessible name "Label Keys" ("Delete Delete"). Two kinds of test then stay green while checking nothing: an absence check by the plain label (`query_by_label("Cut").is_none()`), and `get_all_by_label("Delete").last()` meant for the menu, which now finds a header or row button of the same word. Use `has_menu_row` (tests/app/common.rs) for absence, and `popup_item` with the keyed name to click.
