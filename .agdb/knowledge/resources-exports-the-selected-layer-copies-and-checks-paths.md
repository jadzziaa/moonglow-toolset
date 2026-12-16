---
type: Decision
title: Resources exports the selected layer copies and checks paths before writing
description: "Resources keeps selection for one filtered listing. The header exports all shown files, including overridden copies. Both routes use exact layer identities and check the whole batch for destination conflicts."
tags: []
status: stable
generated: { by: agdb/0.2.1, at: 2026-12-16T11:30:54Z }
touches: ["crates/mg-ui/src/browser.rs:plan_export", "crates/mg-ui/src/browser.rs:export_as_job", crates/mg-ui/tests/app/resources.rs]
asks:
  - Why are indices safe for Resources selection but unsafe for a saved tab?
  - What prevents two overridden copies from writing the same file on export?
  - Why can Export N as Files show a different count from the resource count?
fingerprint: v3-815ebe2146802600.eee963167ea7d5b4.e94a18b5f218f54b.1a05b0a5914157c4/76786b418f126808/4516881cad2853d1
created: 2026-12-16
author: August
---
## Selection and copies

The browser's cursor is a position in the filtered list. The selection and Shift anchor are indices into its entries. One key can have many copies, even in layers with the same label. Rebuilding the listing or changing the filters clears the selection and anchor. Ctrl or Command toggles a row, Shift ranges from the last clicked row as in other lists. A right click on a selected row offers Export Selected as Files. The single-row commands still use the clicked row.

The header exports all eligible listed rows regardless of selection. The panel reports winning resources and lower copies separately, while the export count includes both. The game's own synthetic dialog.tlk is excluded. A real dialog.tlk in a hak remains eligible.

## Before writing

The two bulk routes keep the layer index and label with the file through the existing-files question. A changed load order cancels the pending export. Recheck sources after the job refreshes the module layer and use get_in to read each copy. Picking by label alone can silently pick a different layer.

Lower copies use sanitized layer folders. Different labels can collapse onto the same path even in an empty destination. Check case-insensitively before writing. Replace also needs the temporary sibling to be free. Reserve it exclusively, as for new files, so a late arrival cannot be truncated. Skip leaves both the existing file and its sibling alone.
