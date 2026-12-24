---
type: Decision
title: Resources exports the selected layer copies and checks paths before writing
description: "How Resources distinguishes a clicked copy, a selection, its dependencies and the full listing, and when an export must stop after a load order change."
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-24T03:03:15Z }
verified:
  - { by: agdb/0.3.0, at: 2026-12-24T02:16:06Z }
  - { by: codex/gpt-6.3-astra, at: 2026-12-24T02:34:35Z }
  - { by: codex/gpt-6.3-astra, at: 2026-12-24T02:54:04Z }
  - { by: codex/gpt-6.3-astra, at: 2026-12-24T03:03:16Z }
  - { by: codex/gpt-6.3-astra, at: 2026-12-24T03:08:23Z }
touches: ["crates/mg-ui/src/browser.rs:plan_export", "crates/mg-ui/src/browser.rs:export_as_job", "crates/mg-ui/src/browser.rs:export_rows", "crates/mg-ui/src/browser/dependencies.rs:gather", crates/mg-ui/tests/app/resources.rs, "crates/mg-ui/src/browser.rs:requested_source", "crates/mg-ui/src/tileset_view.rs:mount_tileset_dir", "crates/mg-ui/src/tileset_view.rs:unmount_tileset_dir", "crates/mg-ui/src/browser.rs:Viewed::load", "crates/mg-ui/src/model_view.rs:Source::data", "crates/mg-ui/src/open_tabs.rs:tab_there"]
asks:
  - Why are indices safe for Resources selection but unsafe for a saved tab?
  - What prevents two overridden copies from writing the same file on export?
  - Why did Resources say the load order changed after Copy to Module?
  - How does Save As pick the correct copy when two layers share a label?
  - Why can Export N as Files show a different count from the resource count?
  - Why does rendering minimaps invalidate a pending export?
  - Why did Save As from a read-only Workshop tab save different bytes from the row?
fingerprint: v3-64bd184a99ee1786.c4bdd905b50c53a8.bb46eeaef4f68c82.2b40fce46ec9d06e.ee5d6022b63f6a28.69b1fe2798cb5316.3b9a365648226f72.52adf38e1a004bf8.cc226da721d6547a.6b84989a9fd71ea2.e409e36058a502af.c831db7f82d6882a/4ae347cd6df88028/80b189242fd7c4d0
created: 2026-12-16
author: August
---
## Selection and copies

The cursor is a filtered list position. Selection and the Shift anchor are entry indices. Rebuilding or filtering clears both. The header exports all listed copies, even with a selection. It counts winning resources and lower copies together. The synthetic game dialog.tlk is excluded. A real dialog.tlk in a hak remains eligible.

Save As and Save as Text use the clicked row's exact layer index even on an unselected row. Both selection commands retain each selected source. For dependencies, gather from the selected bytes and resolve references in the active stack. Deduplicate by key and source. Clearing Include game dependencies removes only the stock dependencies. A failed text conversion stops the export before writing that model.

## Read-only tabs

A saved tab knows only the label. A Workshop item can have the same label for several folders. Look for the key in all layers with that label. If several contain it, point to the row menu in Resources. Preview must never substitute the winning model.

Test the actual View menu and the tab's own Save As and Copy to Module buttons. Both use Viewed::load and the displayed bytes. Calling Action::SaveResource alone misses this path.

## Before writing

The first job can publish edits to the module layer and increment the load order itself. Use the order saved in Progress after that refresh and check each selected source. Once the builder has reviewed the dependencies or seen an overwrite question, require that same order through the write job. Read each copy with get_in.

Even a temporary layer changes the indices. Render Minimap Pictures must call load_order_changed when it mounts the tileset folder and when it removes it. The immediate and delayed paths share unmount_tileset_dir. The delayed path checks for exclusive access each frame without waiting on a worker.

Lower copies use sanitized layer folders. Different labels can collapse onto the same path even in an empty destination. Check case-insensitively before writing. Replace also needs the temporary sibling to be free. Reserve it exclusively, as for new files, so a late arrival cannot be truncated. Skip leaves both the existing file and its sibling alone.
