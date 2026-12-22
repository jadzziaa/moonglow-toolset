---
type: Gotcha
title: Script saves and later actions in one frame
description: When to mark an editor clean and how to check that Save Module sees every script edit.
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-22T08:54:35Z }
touches: [crates/mg-ui/src/script_view.rs, crates/mg-ui/src/side_doc.rs, crates/mg-ui/src/script_field.rs]
asks:
  - Why could saving a script then its module lose the edit on disk?
  - When is it safe to mark a script clean?
  - How do I combine script and module saves in a regression test?
fingerprint: v3-4f94eaa73d41a8ea.cc0bedf084bec8c6/2c191e404d5f58dc/f15ee53443fd61fb.18ea38bb262b7b2d/1c260e39fc6f5d7f/f1d7eb071825056e.a434297cf10ee26b/db2a1867483dc948/fd7e040f1e1be79d
created: 2026-12-22
author: august
---
The window takes the current action queue as a batch. Pushing another action runs it later. When a script editor marked the buffer clean and queued SetResource, a Save already in the batch skipped that buffer, wrote old text and briefly reported no unsaved work. The delayed edit could even reach a different module.

Edit a named script, queue SaveScript(key) followed by Save, step once and open the archive from disk. Check it again after redraws, both with and without automatic compilation. Store edited source synchronously, mark it clean only after the command succeeds and keep the original line endings. Save Resource writes to the workspace. Saving the module writes to disk. Preserve those two steps and the existing Undo boundaries.
