---
type: Decision
title: Export dialog defaults and required area files
description: "Which exports use the saved preference, why a one-time choice is local to the dialog, and what an area still carries when dependencies are off."
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-28T13:28:19Z }
touches: [crates/mg-ui/src/options.rs, crates/mg-ui/src/lib.rs, crates/mg-ui/src/transfer.rs, crates/mg-module/src/transfer.rs]
asks:
  - Why does Include the resources they use turn back on when I export another ERF?
  - Which exports use Export referenced resources by default?
  - Why does Export Changed Resources start with dependencies unchecked?
  - Why do I get GIT and GIC files even with dependencies off?
fingerprint: v3-9882ec1800a094ef.1ac845c35cde694e/703c95d660029226/847803f89b035417.20185f5f54d4f062/a935287cf9067f08/6518321a6fc00544.e522567a4279509c/f156fa2b653fd3ca/b0eb91dfc3dac094.bece94d8398eb043/c054a001d0bf162d/0f2d49838d3a1f08
created: 2026-12-28
author: august
---
Use the saved choice when handling `Action::ExportDialog`. File, the module tree, palettes and the NUI Creator share that action. The negative setting `no_export_dependencies` preserves the checked default when an older settings file lacks the field. Only Options changes the saved choice. Editing a draft affects just that export, including its loose files button.

Keep `ExportDraft::default()` unchecked. Export Changed Resources uses that default so a small handoff does not silently pick up unrelated assets. Select Changed in an existing dialog extends the selection and leaves the checkbox alone.

Without dependencies, `with_companions` keeps each selected area's ARE, GIT and GIC together. Dropping the GIT would lose the placed objects on import. This is separate from following references to other module resources in `plan_export` and from append or overwrite choices for an existing archive.
