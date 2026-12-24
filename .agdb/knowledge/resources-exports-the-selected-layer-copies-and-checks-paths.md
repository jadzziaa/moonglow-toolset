---
type: Decision
title: Resources exports the selected layer copies and checks paths before writing
description: "How Resources distinguishes a clicked copy, a selection, its dependencies and the full listing, and when an export must stop after a load order change."
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-24T02:32:21Z }
verified:
  - { by: agdb/0.3.0, at: 2026-12-24T02:16:06Z }
  - { by: codex/gpt-6.3-astra, at: 2026-12-24T02:34:35Z }
touches: ["crates/mg-ui/src/browser.rs:plan_export", "crates/mg-ui/src/browser.rs:export_as_job", "crates/mg-ui/src/browser.rs:export_rows", "crates/mg-ui/src/browser/dependencies.rs:gather", crates/mg-ui/tests/app/resources.rs]
asks:
  - Why are indices safe for Resources selection but unsafe for a saved tab?
  - What prevents two overridden copies from writing the same file on export?
  - Why did Resources say the load order changed after Copy to Module?
  - How does Save As pick the correct copy when two layers share a label?
  - Why can Export N as Files show a different count from the resource count?
fingerprint: v3-3b9879203d2445c3.6d2fd5886ac8e2d4.f1e75d1ea282436f.ee5d6022b63f6a28.6ee7963132a49dd2.c831db7f82d6882a/fcac5251a173bc37/1b2bf4c90e43ae2d
created: 2026-12-16
author: August
---
## Selection and copies

The cursor is a filtered list position. Selection and the Shift anchor are entry indices. Rebuilding or filtering clears both. The header exports all listed copies, even with a selection. It counts winning resources and lower copies together. The synthetic game dialog.tlk is excluded. A real dialog.tlk in a hak remains eligible.

Save As and Save as Text use the clicked row's exact layer index even on an unselected row. Choosing the first layer with its label can silently save a different copy. Both selection commands retain each selected source. For dependencies, gather from the selected bytes and resolve references in the active stack. Deduplicate by key and source. Clearing Include game dependencies removes only the stock dependencies. A failed text conversion stops the export before writing that model.

## Before writing

The first job can publish edits to the module layer and increment the load order itself. Use the order in its Context after that refresh and check each selected source. Once the builder has reviewed the dependencies or seen an overwrite question, require that same order through the write job. Read each copy with get_in.

Lower copies use sanitized layer folders. Different labels can collapse onto the same path even in an empty destination. Check case-insensitively before writing. Replace also needs the temporary sibling to be free. Reserve it exclusively, as for new files, so a late arrival cannot be truncated. Skip leaves both the existing file and its sibling alone.
