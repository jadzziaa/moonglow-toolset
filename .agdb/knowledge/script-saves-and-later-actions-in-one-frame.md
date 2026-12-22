---
type: Gotcha
title: Script saves and later actions in one frame
description: "When to mark an editor clean, refresh a background script, and check the script against the module."
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-22T11:34:55Z }
touches: [crates/mg-ui/src/script_view.rs, crates/mg-ui/src/side_doc.rs, crates/mg-ui/src/script_field.rs, crates/mg-ui/src/nui_view/events.rs, "crates/mg-ui/src/lib.rs:apply"]
asks:
  - Why could saving a script then its module lose the edit on disk?
  - When is it safe to mark a script clean?
  - How do I combine script and module saves in a regression test?
  - When should a closed script editor receive changes from NUI Creator?
fingerprint: v3-ef91074eedc78eca.fb52946c67597ebc.4ed153654922da32/854e58e726da40a5/b34f70e5bae0d75e.cc0bedf084bec8c6/61dd6c5b4279ac1c/215d49eb424d03cf.033890a66ddf9afa/3fd7e9463e9b8ce4/2027050c3495d0f1.a434297cf10ee26b/db2a1867483dc948/fd7e040f1e1be79d
created: 2026-12-22
author: august
---
The window takes the current action queue as a batch. Pushing another action runs it later. When a script editor marked the buffer clean and queued SetResource, a Save already in the batch skipped that buffer, wrote old text and briefly reported no unsaved work. The delayed edit could even reach a different module.

Edit a named script, queue SaveScript(key) followed by Save, step once and open the archive from disk. Check it again after redraws, both with and without automatic compilation. Store edited source synchronously, mark it clean only after the command succeeds and keep the original line endings. Save Resource writes to the workspace. Saving the module writes to disk. Preserve those two steps and the existing Undo boundaries.

NUI Creator stores the typed text before it queues the generated edit. A closed script tab can still have a saved buffer. Refresh the clean buffer only after the workspace accepts a script change. Updating it in advance can show an edit the module refused. Test the buffer before drawing the tab again, and check each Undo step against the stored script. The regression is in the separate mg-ui test binary nui.
