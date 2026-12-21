---
type: Decision
title: Keep preview answers scoped to one live object and provider
description: "An area and a model view share one answer per active plugin, with fresh bindings after list edits and tracked 2DA reads, including misses."
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-21T12:07:03Z }
touches: ["crates/mg-ui/src/preview_values/mod.rs:accept", "crates/mg-ui/src/preview_values/mod.rs:bindings", "crates/mg-ui/src/preview_values/target.rs:Changes", "crates/mg-ui/src/preview_values/views.rs:area", "crates/mg-area/src/scene.rs:update_previews"]
asks:
  - Why did an answer for a deleted creature appear on its neighbor?
  - What should invalidate a material preview after a 2DA edit?
  - How do I keep a preview out of a saved blueprint or an exported model?
  - Why does a backup plugin folder cause repeated preview jobs on idle frames?
fingerprint: v3-40b88c5f09d55af3.364fe361fcf4c201.d57c52a810fcfd0e.7675aa721089967e.c3cff2ea5b35f56a.46cd0e64acada0f7
created: 2026-12-21
author: august
---
The place of a creature in its GIT list is useful only while that list keeps the same bindings. A top-level list edit, whole-resource replacement or unknown edit discards the affected bindings. A nested field edit changes only the owning object and its held-item previews. Process workspace and selection changes before accepting replies. Match the unique pending ticket even if the plugin ID, area and list position are identical.

Record each table lookup before resolving it. A missing table can become available while the worker runs, so check the workspace change stamp of every table read on receipt. Refresh only its readers when the table changes. A different workspace or load order invalidates all results.

The area scene composes a private copy just before drawing a changed object. Model tabs include the answer version in their reuse check. Keep the original previews available to the export paths. Loaded views retain their answers when another tab covers them, so the Plugins tab can explain failures and retry them.

Bind one active plugin per ID, in the order of enabled_plugins. The project already takes precedence there. A backup folder can repeat an installed ID. Binding twice consumes the previous entry on the first visit, then treats the second visit as a change. That discarded valid answers and rescheduled work on every idle redraw.
