---
type: Decision
title: Keep preview answers scoped to one live object and provider
description: "An area and a model view share the preview of a placed object, with fresh bindings after list edits and tracked 2DA reads, including misses."
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-21T11:50:29Z }
touches: ["crates/mg-ui/src/preview_values/mod.rs:accept", "crates/mg-ui/src/preview_values/target.rs:Changes", "crates/mg-ui/src/preview_values/views.rs:area", "crates/mg-area/src/scene.rs:update_previews"]
asks:
  - Why did an answer for a deleted creature appear on its neighbor?
  - What should invalidate a material preview after a 2DA edit?
  - How do I keep a preview out of a saved blueprint or an exported model?
  - Why keep preview jobs for areas behind the Plugins tab?
fingerprint: v3-2643717e5e7bca6e.364fe361fcf4c201.d57c52a810fcfd0e.c3cff2ea5b35f56a.af59763889fb711b
created: 2026-12-21
author: august
---
The place of a creature in its GIT list is useful only while that list keeps the same bindings. A top-level list edit, whole-resource replacement or unknown edit discards the affected bindings. A nested field edit changes only the owning object and its held-item previews. Process workspace and selection changes before accepting replies. Match the unique pending ticket even if the plugin ID, area and list position are identical.

Record each table lookup before resolving it. A missing table can become available while the worker runs, so check the workspace change stamp of every table read on receipt. Refresh only its readers when the table changes. A different workspace or load order invalidates all results.

The area scene composes a private copy just before drawing a changed object. Model tabs include the answer version in their reuse check. Keep the original previews available to the export paths. Loaded views retain their answers when another tab covers them, so the Plugins tab can explain failures and retry them.
