---
type: Gotcha
title: "A test that clicks a submenu's name can click the submenu's row instead"
description: "Why a UI test that opens a context submenu with open_submenu fails in a small window, and how to open it instead."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-08T21:43:16Z }
touches: ["crates/mg-ui/tests/app/common.rs:open_submenu", crates/mg-ui/tests/app/bake.rs, crates/mg-ui/tests/app/dialog_pattern/openers_world.rs]
asks:
  - Why does open_submenu close the menu at the least window size?
  - Why is Bake Walkmesh to Transform not found after opening Position?
  - "How do I open a submenu of the area view's menu in a small test window?"
fingerprint: v2-789a6fedde9cafe8
created: 2026-12-08
author: augustaugur
---
In a small window (LEAST_WINDOW_SIZE, 420 by 320, or the dialog pattern's windows) a submenu has no room beside its menu, so egui puts it over the menu and it covers the submenu's own row. common::open_submenu hovers the row (the submenu opens on hover) and then clicks its center: the click lands on the submenu's row under it (Position: Drop to Ground), runs it and closes every menu. It showed when the area view's menus took their keys at the right (Context menus rework, keys such as PageDown widen the Position submenu). Open such a submenu with the pointer rested on it and wait for a row: h.hover_at(popup_item(h, name).rect().center()); until(h, ..., |h| h.query_by_label(row).is_some()) (bake.rs position_menu, openers_world.rs hover_submenu). Do not click.
